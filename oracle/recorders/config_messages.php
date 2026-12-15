<?php

// The messages of league/config's ValidationException (nette/schema's
// texts) for the schema features the port uses. Each case names a
// schema that tests/config_messages_test.rs builds the same way.

declare(strict_types=1);

require '/oracle/vendor/autoload.php';

use League\Config\Configuration;
use Nette\Schema\Expect;

$schemas = [
    'int' => fn () => Expect::int(),
    'int_required' => fn () => Expect::int()->required(),
    'int_min0' => fn () => Expect::int()->min(0)->default(16),
    'string' => fn () => Expect::string(),
    'bool' => fn () => Expect::bool(true),
    'type_int' => fn () => Expect::type('int')->default(PHP_INT_MAX),
    'union' => fn () => Expect::type('string|string[]|bool'),
    'list_of_string' => fn () => Expect::listOf('string')->default([]),
    'array_of_string' => fn () => Expect::arrayOf(Expect::string()),
    'any_of' => fn () => Expect::anyOf('strip', 'allow', 'escape')->default('allow'),
    'any_of_bool' => fn () => Expect::anyOf(false, 'per_environment', 'per_document'),
    'structure' => fn () => Expect::structure([
        'block_separator' => Expect::string("\n"),
        'inner_separator' => Expect::string("\n"),
        'soft_break' => Expect::string("\n"),
    ]),
];

$values = [
    'int' => 42,
    'negative' => -3,
    'string' => 'not an integer value',
    'long_string' => 'a rather long string value, longer than fifteen',
    'bool' => true,
    'false' => false,
    'null' => null,
    'float' => 1.5,
    'list' => ['a', 'b'],
    'list_with_int' => ['a', 3],
    'map' => ['a' => 'x'],
    'structure_ok' => ['soft_break' => '<br>'],
    'structure_typo' => ['soft_brake' => '<br>'],
    'structure_bad' => ['soft_break' => 3],
    'structure_far' => ['zzzzzzzz' => 1],
];

$out = [];
foreach ($schemas as $schema => $make) {
    foreach ($values as $value => $data) {
        $config = new Configuration(['opt' => $make()]);
        $config->set('opt', $data);
        try {
            $out[] = ['schema' => $schema, 'value' => $value, 'result' => $config->get('opt')];
        } catch (\League\Config\Exception\ValidationException $e) {
            $out[] = ['schema' => $schema, 'value' => $value, 'messages' => $e->getMessages()];
        }
    }
    $config = new Configuration(['opt' => $make()]);
    try {
        $out[] = ['schema' => $schema, 'value' => '(unset)', 'result' => $config->get('opt')];
    } catch (\League\Config\Exception\ValidationException $e) {
        $out[] = ['schema' => $schema, 'value' => '(unset)', 'messages' => $e->getMessages()];
    }
}

echo json_encode($out, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_PRESERVE_ZERO_FRACTION), "\n";
