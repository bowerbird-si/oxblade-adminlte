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
        'menu' => menu($case),
        default => throw new InvalidArgumentException("unknown fn {$case['fn']}"),
    };
}


/** Run the real layout and views in a fresh Laravel app for each case. */
function layout(array $case): array
{
    $app = oracleApp();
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

function oracleApp(): \Illuminate\Foundation\Application
{
    return \Orchestra\Testbench\Foundation\Application::create(
        options: ['extra' => ['providers' => [\JeroenNoten\LaravelAdminLte\AdminLteServiceProvider::class]]]
    );
}


/** Run the original provider, builder and default filters with deterministic app bindings. */
function menu(array $case): array
{
    $app = oracleApp();
    $app->instance('request', \Illuminate\Http\Request::create($case['url']));
    $app['url']->setRequest($app['request']);
    $app['router']->get('/reports/{period}', static fn () => '')->name('report');
    $app['router']->getRoutes()->refreshNameLookups();
    foreach ($case['allows'] ?? [] as $ability => $modelArgs) {
        \Illuminate\Support\Facades\Gate::define($ability, static fn (?object $user, ...$args) => $args === $modelArgs);
    }
    config([
        'adminlte.menu' => $case['items'],
        'adminlte.layout_topnav' => $case['topnav'] ?? false,
    ]);
    $app['events']->listen(
        \JeroenNoten\LaravelAdminLte\Events\BuildingMenu::class,
        static function ($event) use ($case): void {
            foreach ($case['operations'] ?? [] as $args) {
                $method = array_shift($args);
                if (! in_array($method, ['addBefore', 'addAfter', 'addIn', 'remove'], true)) {
                    throw new InvalidArgumentException('unexpected menu operation');
                }
                $event->menu->$method(...$args);
            }
        }
    );

    $menu = new \JeroenNoten\LaravelAdminLte\AdminLte(config('adminlte.filters'));
    $sections = [];
    foreach (['sidebar', 'navbar-left', 'navbar-right', 'navbar-user'] as $name) {
        $sections[$name] = array_values(array_map(
            static fn ($item) => is_array($item) ? ($item['key'] ?? $item['text'] ?? null) : $item,
            $menu->menu($name)
        ));
    }
    return ['items' => $menu->menu(), 'sections' => $sections];
}
