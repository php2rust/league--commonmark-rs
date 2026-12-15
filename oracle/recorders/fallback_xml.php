<?php
// FallbackNodeXmlRenderer's tag name and attributes for each node class
// this port has, for crates/commonmark/tests/data/fallback_xml.json
// (scripts/record.sh fallback-xml): getXmlAttributes() reads the node's
// data and its own properties through reflection, so the Rust nodes list
// theirs (NodeValue::properties()) in the order recorded here. Each case:
// the case name, the tag name and the attributes as [name, value] pairs.

require '/oracle/vendor/autoload.php';

use League\CommonMark\Extension\CommonMark\Node\Block as B;
use League\CommonMark\Extension\CommonMark\Node\Inline as I;
use League\CommonMark\Extension\SmartPunct\Quote;
use League\CommonMark\Node\Block\Document;
use League\CommonMark\Node\Block\Paragraph;
use League\CommonMark\Node\Inline\Newline;
use League\CommonMark\Node\Inline\Text;
use League\CommonMark\Xml\FallbackNodeXmlRenderer;

$listData = new B\ListData();
$listData->start = 3;
$listData->padding = 2;
$listData->type = B\ListBlock::TYPE_ORDERED;
$listData->delimiter = B\ListBlock::DELIM_PAREN;
$listData->markerOffset = 1;

$fenced = new B\FencedCode(3, '~', 4);
$fenced->setInfo('php');
$fenced->setLiteral('echo 1;');

$html = new B\HtmlBlock(B\HtmlBlock::TYPE_2_COMMENT);
$html->setLiteral('<!-- x -->');

$indented = new B\IndentedCode();
$indented->setLiteral('code');

$list = new B\ListBlock($listData);
$list->setTight(true);

$withData = new Paragraph();
$withData->data->set('attributes/id', 'x');
$withData->data->set('foo', 'bar');
$withData->data->set('n', 5);
$withData->data->set('flag', true);

$cases = [
    'document' => new Document(),
    'paragraph' => new Paragraph(),
    'paragraph_with_data' => $withData,
    'text' => new Text('a & b'),
    'newline_hard' => new Newline(Newline::HARDBREAK),
    'newline_soft' => new Newline(Newline::SOFTBREAK),
    'block_quote' => new B\BlockQuote(),
    'fenced_code' => $fenced,
    'heading' => new B\Heading(3),
    'html_block' => $html,
    'indented_code' => $indented,
    'list_block' => $list,
    'list_item' => new B\ListItem($listData),
    'thematic_break' => new B\ThematicBreak(),
    'code' => new I\Code('x'),
    'emphasis' => new I\Emphasis('*'),
    'strong' => new I\Strong('__'),
    'html_inline' => new I\HtmlInline('<b>'),
    'link' => new I\Link('/url', 'label', 'title'),
    'image' => new I\Image('/img', null, ''),
    'quote' => new Quote('"'),
];

$renderer = new FallbackNodeXmlRenderer();
$out = [];
foreach ($cases as $name => $node) {
    $attrs = [];
    foreach ($renderer->getXmlAttributes($node) as $key => $value) {
        $attrs[] = [$key, $value];
    }
    $out[] = [$name, $renderer->getXmlTagName($node), $attrs];
}

echo json_encode(['php' => PHP_VERSION, 'cases' => $out], JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE), "\n";
