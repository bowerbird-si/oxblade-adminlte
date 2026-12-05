<?php

// Render the pinned PHP package with Laravel and record deterministic output and provenance.

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
@mkdir($outDir, 0o755, true);

$installed = json_decode((string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'), true);
$versions = [];
foreach ($installed['packages'] ?? $installed as $package) {
    $versions[$package['name']] = $package['version'];
}
ksort($versions);

foreach (glob($casesDir . '/*.json') ?: [] as $file) {
    $group = basename($file, '.json');
    $cases = json_decode((string) file_get_contents($file), true, flags: JSON_THROW_ON_ERROR);
    $out = [];
    foreach ($cases['cases'] as $case) {
        $out[] = ['id' => $case['id'], 'out' => dispatch($case)];
    }
    $fixture = [
        'generated_by' => [
            'generator' => 'conformance/php/generate.php',
            'php' => PHP_VERSION,
            'packages' => $versions,
        ],
        'group' => $group,
        'cases' => $out,
    ];
    file_put_contents("$outDir/$group.json", json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n");
}

/** @param array<string, mixed> $case */
function dispatch(array $case): mixed
{
    return match ($case['fn']) {
        'layout' => layout($case),
        default => throw new InvalidArgumentException("unknown fn {$case['fn']}"),
    };
}


/** Run the real layout and views in a fresh Laravel app for each case. */
function layout(array $case): array
{
    $app = \Orchestra\Testbench\Foundation\Application::create(
        options: ['extra' => ['providers' => [\JeroenNoten\LaravelAdminLte\AdminLteServiceProvider::class]]]
    );
    $app->setLocale($case['locale']);
    foreach ($case['config'] as $key => $value) {
        config(["adminlte.$key" => $value]);
    }

    $helper = new \JeroenNoten\LaravelAdminLte\Helpers\LayoutHelper();
    $html = $app['view']->make('adminlte::page')->render();

    return [
        'body_classes' => $helper->makeBodyClasses(),
        'wrapper_classes' => $helper->makeWrapperClasses(),
        'content_classes' => $helper->makeContentWrapperClasses(),
        'html_attributes' => $helper->makeHtmlData(),
        'sidebar_nav_classes' => $helper->makeSidebarNavClasses(),
        'has_sidebar' => str_contains($html, '<aside class="app-sidebar'),
        'has_footer' => str_contains($html, '<footer class="app-footer'),
    ];
}
