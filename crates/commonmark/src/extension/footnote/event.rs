//! The footnote listeners: they create the anonymous footnotes, drop the
//! orphaned footnotes and references, number the references and gather
//! the footnotes at the end of the document.
//!
//! Upstream: league/commonmark src/Extension/Footnote/Event/AnonymousFootnotesListener.php src/Extension/Footnote/Event/FixOrphanedFootnotesAndRefsListener.php src/Extension/Footnote/Event/GatherFootnotesListener.php src/Extension/Footnote/Event/NumberFootnotesListener.php

use std::collections::{BTreeMap, HashMap, HashSet};

use php2rs_compatibility_tools::value::{Key, PhpArray, Value, ops};

use super::node::{Footnote, FootnoteBackref, FootnoteContainer, FootnoteRef};
use crate::config::ReadOnlyConfiguration;
use crate::environment::Aware;
use crate::event::DocumentParsedEvent;
use crate::exception::Result;
use crate::node::Node;
use crate::node::block::{Document, Paragraph};
use crate::node::inline::Text;
use crate::node::node_iterator::FLAG_BLOCKS_ONLY;
use crate::normalizer::TextNormalizer;
use crate::reference::{Reference, SharedReferenceMap, shared_reference_map};
use crate::renderer::ConfigurationSlot;

/// `$this->config->get($key)` as a string.
fn config_string(config: &ConfigurationSlot, class: &str, key: &str) -> Result<String> {
    let value = config.get(class, key)?;
    Ok(ops::to_string(&value).map_or_default(|s| s.to_string_lossy().into_owned()))
}

/// The reference of a footnote node (`getReference()`), if it is one.
fn reference_of(node: &Node) -> Option<Reference> {
    if let Some(footnote) = node.downcast::<Footnote>() {
        return Some(footnote.get_reference().clone());
    }
    if let Some(footnote_ref) = node.downcast::<FootnoteRef>() {
        return Some(footnote_ref.get_reference().clone());
    }
    node.downcast::<FootnoteBackref>()
        .map(|backref| backref.get_reference().clone())
}

/// `$document->getReferenceMap()`.
fn reference_map(document: &Node) -> SharedReferenceMap {
    document
        .downcast::<Document>()
        .map_or_else(shared_reference_map, |document| {
            document.get_reference_map()
        })
}

/// `AnonymousFootnotesListener`: turns each anonymous footnote reference
/// into a footnote.
#[derive(Debug, Default)]
pub struct AnonymousFootnotesListener {
    config: ConfigurationSlot,
}

const ANONYMOUS_FOOTNOTES_LISTENER: &str =
    "League\\CommonMark\\Extension\\Footnote\\Event\\AnonymousFootnotesListener";

impl Aware for AnonymousFootnotesListener {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        Ok(())
    }
}

impl AnonymousFootnotesListener {
    /// `onDocumentParsed($event)`.
    ///
    /// # Errors
    ///
    /// When an option cannot be read.
    pub fn on_document_parsed(&self, event: &DocumentParsedEvent) -> Result<()> {
        let document = event.get_document();

        // Labels of anonymous footnotes come from their text, so they must
        // be kept apart from explicit labels. Labels are compared like ids
        // and reference map keys, so ones that differ only in case are the
        // same.
        let mut taken_labels: HashMap<String, i64> = HashMap::new();
        let mut anonymous_refs: Vec<Node> = Vec::new();

        for node in document.iterator(0) {
            let anonymous = node
                .downcast::<FootnoteRef>()
                .map(|footnote_ref| footnote_ref.get_content().is_some());
            if anonymous == Some(true) {
                anonymous_refs.push(node);
            } else if (anonymous.is_some() || node.is::<Footnote>())
                && let Some(reference) = reference_of(&node)
            {
                taken_labels.insert(TextNormalizer::normalize_text(reference.get_label()), 1);
            }
        }

        for node in anonymous_refs {
            let (text, existing_reference) = {
                let Some(footnote_ref) = node.downcast::<FootnoteRef>() else {
                    continue;
                };
                (
                    footnote_ref.get_content().unwrap_or_default().to_owned(),
                    footnote_ref.get_reference().clone(),
                )
            };
            let label = Self::claim_label(existing_reference.get_label(), &mut taken_labels);

            if label != existing_reference.get_label() {
                let reference = Reference::new(
                    &label,
                    &format!(
                        "#{}{label}",
                        config_string(
                            &self.config,
                            ANONYMOUS_FOOTNOTES_LISTENER,
                            "footnote/footnote_id_prefix"
                        )?
                    ),
                    existing_reference.get_title(),
                );
                if let Some(mut footnote_ref) = node.downcast_mut::<FootnoteRef>() {
                    footnote_ref.set_reference(reference);
                }
            }

            // Anonymous footnote needs to create a footnote from its content
            let new_reference = Reference::new(
                &label,
                &format!(
                    "#{}{label}",
                    config_string(
                        &self.config,
                        ANONYMOUS_FOOTNOTES_LISTENER,
                        "footnote/ref_id_prefix"
                    )?
                ),
                existing_reference.get_title(),
            );

            let paragraph = Node::new(Paragraph::default());
            paragraph.append_child(&Text::node(text))?;
            paragraph.append_child(&FootnoteBackref::node(new_reference.clone()))?;

            let footnote = Footnote::node(new_reference);
            footnote.append_child(&paragraph)?;

            document.append_child(&footnote)?;
        }

        Ok(())
    }

    /// `claimLabel($label, $takenLabels)`: the label, with a suffix when
    /// it is taken; `taken_labels` maps each taken label to the next
    /// suffix to try for it.
    fn claim_label(label: &str, taken_labels: &mut HashMap<String, i64>) -> String {
        let mut key = TextNormalizer::normalize_text(label);
        let mut label = label.to_owned();
        if let Some(&first) = taken_labels.get(&key) {
            let mut suffix = first;
            while taken_labels.contains_key(&format!("{key}-{suffix}")) {
                suffix += 1;
            }

            taken_labels.insert(key.clone(), suffix + 1);
            label = format!("{label}-{suffix}");
            key = format!("{key}-{suffix}");
        }

        taken_labels.insert(key, 1);

        label
    }
}

/// `FixOrphanedFootnotesAndRefsListener`: removes the footnotes nothing
/// uses and turns references to missing footnotes back into text.
#[derive(Debug, Default)]
pub struct FixOrphanedFootnotesAndRefsListener {
    config: ConfigurationSlot,
}

const FIX_ORPHANED_LISTENER: &str =
    "League\\CommonMark\\Extension\\Footnote\\Event\\FixOrphanedFootnotesAndRefsListener";

impl Aware for FixOrphanedFootnotesAndRefsListener {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        Ok(())
    }
}

impl FixOrphanedFootnotesAndRefsListener {
    /// `onDocumentParsed($event)`.
    ///
    /// # Errors
    ///
    /// When an option cannot be read or the tree cannot be changed.
    pub fn on_document_parsed(&self, event: &DocumentParsedEvent) -> Result<()> {
        let document = event.get_document();

        // Footnotes are numbered from 1 in the order the walk finds them; 0
        // stands for "no footnote" (the body).
        // First definition of each label, which is matched like ReferenceMap
        // does
        let mut definitions: HashMap<String, usize> = HashMap::new();
        // References, by ID of the innermost enclosing footnote (0 for none)
        let mut refs_in: HashMap<usize, Vec<Node>> = HashMap::new();
        let mut footnotes: Vec<Node> = Vec::new();
        // ID of the footnote each footnote is defined in (0 for none)
        let mut outer: Vec<usize> = Vec::new();
        let mut enclosing: Vec<usize> = vec![0];

        for walker_event in document.walker() {
            let node = walker_event.get_node();
            if node.is::<Footnote>() {
                if !walker_event.is_entering() {
                    enclosing.pop();
                    continue;
                }

                let id = footnotes.len() + 1;
                outer.push(enclosing.last().copied().unwrap_or(0));
                enclosing.push(id);
                footnotes.push(node.clone());
                if let Some(reference) = reference_of(node) {
                    definitions
                        .entry(TextNormalizer::normalize_text(reference.get_label()))
                        .or_insert(id);
                }
            } else if node.is::<FootnoteRef>() && walker_event.is_entering() {
                refs_in
                    .entry(enclosing.last().copied().unwrap_or(0))
                    .or_default()
                    .push(node.clone());
            }
        }

        // A footnote is used when it is referenced from the body or from
        // another used footnote
        let mut used: HashSet<usize> = HashSet::new();
        let mut queue: Vec<usize> = vec![0];
        while let Some(id) = queue.pop() {
            for footnote_ref in refs_in.get(&id).into_iter().flatten() {
                let Some(reference) = reference_of(footnote_ref) else {
                    continue;
                };
                let label = reference.get_label();
                let Some(&footnote_id) = definitions.get(&TextNormalizer::normalize_text(label))
                else {
                    footnote_ref.replace_with(&Text::node(format!("[^{label}]")))?;
                    continue;
                };

                // The other listeners compare labels exactly, so give the
                // reference the label of its definition
                let definition = footnotes.get(footnote_id - 1).and_then(reference_of);
                if let Some(definition) = definition.filter(|d| d.get_label() != label) {
                    let defined_label = definition.get_label();
                    let prefix = config_string(
                        &self.config,
                        FIX_ORPHANED_LISTENER,
                        "footnote/footnote_id_prefix",
                    )?;
                    if let Some(mut footnote_ref) = footnote_ref.downcast_mut::<FootnoteRef>() {
                        footnote_ref.set_reference(Reference::new(
                            defined_label,
                            &format!("#{prefix}{defined_label}"),
                            defined_label,
                        ));
                    }
                }

                if !used.insert(footnote_id) {
                    continue;
                }

                queue.push(footnote_id);
            }
        }

        for (index, footnote) in footnotes.iter().enumerate() {
            let outer_id = outer.get(index).copied().unwrap_or(0);
            if !used.contains(&(index + 1)) {
                footnote.detach();
            } else if outer_id != 0 && !used.contains(&outer_id) {
                // Keep a used footnote that was defined inside an unused one
                document.append_child(footnote)?;
            }
        }

        Ok(())
    }
}

/// `GatherFootnotesListener`: moves the footnotes into a container at the
/// end of the document, in the order of their first references, and adds
/// their backrefs.
#[derive(Debug, Default)]
pub struct GatherFootnotesListener {
    config: ConfigurationSlot,
}

const GATHER_FOOTNOTES_LISTENER: &str =
    "League\\CommonMark\\Extension\\Footnote\\Event\\GatherFootnotesListener";

impl Aware for GatherFootnotesListener {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        Ok(())
    }
}

impl GatherFootnotesListener {
    /// `onDocumentParsed($event)`.
    ///
    /// # Errors
    ///
    /// When an option cannot be read or the tree cannot be changed.
    pub fn on_document_parsed(&self, event: &DocumentParsedEvent) -> Result<()> {
        let document = event.get_document();
        let mut footnotes: BTreeMap<i64, Node> = BTreeMap::new();
        let mut definitions: Vec<(String, Node)> = Vec::new();
        let mut defined: HashSet<String> = HashSet::new();
        let mut discarded: Vec<Node> = Vec::new();

        let backrefs = match document
            .data()
            .get_or("footnote/backrefs", Value::Array(PhpArray::new()))?
        {
            Value::Array(backrefs) => backrefs,
            _ => PhpArray::new(),
        };

        // A label may be defined more than once. Only the first definition
        // is used, matching how duplicate link reference definitions are
        // resolved; the rest are discarded below.
        //
        // Keeping just one definition per label is also what bounds the work
        // done here: every definition sharing a label claims that label's
        // entire backref list, so N duplicate definitions of a label
        // referenced M times would otherwise produce M * N backrefs - a
        // denial of service vector, since both are attacker-controlled.
        //
        // Nodes are collected rather than detached here because detaching
        // mid-iteration would truncate the walk.
        for node in document.iterator(FLAG_BLOCKS_ONLY) {
            if !node.is::<Footnote>() {
                continue;
            }

            let Some(reference) = reference_of(&node) else {
                continue;
            };
            let label = reference.get_label().to_owned();
            if defined.contains(&label) {
                discarded.push(node);
                continue;
            }

            defined.insert(label.clone());
            definitions.push((label, node));
        }

        let reference_map = reference_map(document);
        for (label, node) in &definitions {
            // Look for existing reference with footnote label
            let reference = reference_map.borrow_mut().get(label);
            if let Some(reference) = reference {
                // Use numeric title to get footnotes order
                footnotes.insert(
                    ops::to_int(&Value::from(reference.get_title())),
                    node.clone(),
                );
            } else {
                // Footnote call is missing, append footnote at the end
                footnotes.insert(i64::MAX, node.clone());
            }
        }

        for duplicate in discarded {
            duplicate.detach();
        }

        // Only add a footnote container if there are any
        if footnotes.is_empty() {
            return Ok(());
        }

        let container = Self::get_footnotes_container(document)?;

        for footnote in footnotes.values() {
            container.append_child(footnote)?;
        }

        // Where backrefs go depends on a footnote's last child, so nested
        // footnotes must have been moved out first
        let footnote_id_prefix = config_string(
            &self.config,
            GATHER_FOOTNOTES_LISTENER,
            "footnote/footnote_id_prefix",
        )?;
        for (_, node) in &definitions {
            let Some(reference) = reference_of(node) else {
                continue;
            };
            let key = format!("#{footnote_id_prefix}{}", reference.get_destination());
            if let Some(Value::Array(node_backrefs)) = backrefs.get(&Key::from(key.as_str())) {
                self.create_backrefs(node, node_backrefs)?;
            }
        }

        Ok(())
    }

    fn get_footnotes_container(document: &Node) -> Result<Node> {
        let footnote_container = FootnoteContainer::node();
        document.append_child(&footnote_container)?;

        Ok(footnote_container)
    }

    /// `createBackrefs($node, $backrefs)`: a backref for each of the
    /// references (`Reference` objects) pointing to the footnote.
    fn create_backrefs(&self, node: &Node, backrefs: &PhpArray) -> Result<()> {
        // Backrefs go at the end of the footnote's last paragraph. When the
        // footnote ends with another block, such as a list or a code block,
        // they go after that block instead, as in cmark-gfm.
        let target = node
            .last_child()
            .filter(Node::is::<Paragraph>)
            .unwrap_or_else(|| node.clone());

        let ref_id_prefix = config_string(
            &self.config,
            GATHER_FOOTNOTES_LISTENER,
            "footnote/ref_id_prefix",
        )?;
        for backref in backrefs.values() {
            let Some(backref) = backref
                .as_object()
                .and_then(|object| object.downcast_ref::<Reference>())
            else {
                continue;
            };
            target.append_child(&FootnoteBackref::node(Reference::new(
                backref.get_label(),
                &format!("#{ref_id_prefix}{}", backref.get_label()),
                backref.get_title(),
            )))?;
        }

        Ok(())
    }
}

/// `NumberFootnotesListener`: numbers the references, in document order;
/// a label used again gets the same number and a free `__N` suffix.
#[derive(Debug, Default, Clone, Copy)]
pub struct NumberFootnotesListener;

impl Aware for NumberFootnotesListener {}

impl NumberFootnotesListener {
    /// `onDocumentParsed($event)`.
    ///
    /// # Errors
    ///
    /// When the document data cannot be set.
    pub fn on_document_parsed(event: &DocumentParsedEvent) -> Result<()> {
        let document = event.get_document();
        let reference_map = reference_map(document);
        let mut refs: Vec<(Node, Reference, String)> = Vec::new();
        let mut reserved: HashSet<String> = HashSet::new();
        let mut counters: HashMap<String, usize> = HashMap::new();
        let mut suffixes: HashMap<String, i64> = HashMap::new();
        let mut backrefs = PhpArray::new();

        // Reserve even labels which appear later, using the same
        // normalization as ReferenceMap.
        for node in document.iterator(0) {
            let Some(reference) = node
                .downcast::<FootnoteRef>()
                .map(|footnote_ref| footnote_ref.get_reference().clone())
            else {
                continue;
            };

            let key = TextNormalizer::normalize_text(reference.get_label());
            reserved.insert(key.clone());
            refs.push((node, reference, key));
        }

        for (node, existing_reference, key) in refs {
            let mut label = existing_reference.get_label().to_owned();
            // Labels which normalize the same share a suffix counter so they
            // don't re-scan each other's suffixes
            let suffix = suffixes.entry(key).or_insert(1);
            let counter = if let Some(&counter) = counters.get(&label) {
                label = loop {
                    *suffix += 1;
                    let candidate = format!("{label}__{suffix}");
                    if reserved.insert(TextNormalizer::normalize_text(&candidate)) {
                        break candidate;
                    }
                };
                counter
            } else {
                let counter = counters.len() + 1;
                counters.insert(label.clone(), counter);
                counter
            };

            // rewrite reference title to use a numeric link
            let new_reference = Reference::new(
                &label,
                existing_reference.get_destination(),
                &counter.to_string(),
            );

            // Override reference with numeric link
            if let Some(mut footnote_ref) = node.downcast_mut::<FootnoteRef>() {
                footnote_ref.set_reference(new_reference.clone());
            }
            reference_map.borrow_mut().add(new_reference.clone());

            // Store created references for creating FootnoteBackrefs.
            //
            // These are collected into a plain array keyed by the exact
            // destination rather than written straight into $document->data:
            // destinations are built from user-supplied labels, and Data
            // treats both "." and "/" as key path delimiters. Using them as
            // paths would let distinct labels collapse onto a shared entry,
            // or nest one label's entry inside another's.
            let key = Key::from(existing_reference.get_destination());
            let mut list = match backrefs.get(&key) {
                Some(Value::Array(list)) => list.clone(),
                _ => PhpArray::new(),
            };
            let _ = list.push(Value::new_object(new_reference));
            backrefs.insert(key, Value::Array(list));
        }

        document
            .data_mut()
            .set("footnote/backrefs", Value::Array(backrefs))
    }
}
