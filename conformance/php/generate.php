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
        'plugins' => plugins($case),
        'assets' => assets($case),
        'auth' => authView($case),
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


/** Render both passes of the pinned PHP runtime plugin view. */
function plugins(array $case): array
{
    $app = oracleApp();
    config([
        'app.url' => 'https://dashboard.test',
        'adminlte.rtl.enabled' => $case['rtl'] ?? false,
        'adminlte.plugins' => [
            'first' => [
                'name' => 'aliased',
                'active' => $case['active'],
                'files' => [
                    ['type' => 'js', 'asset' => true, 'location' => 'plugins/local.js', 'defer' => true],
                    ['type' => 'css', 'location' => '//assets.test/base-{version}.css', 'rtl' => '//assets.test/rtl-{version}.css'],
                    ['type' => 'js', 'location' => 'https://assets.test/second.js'],
                    ['type' => 'unsupported', 'location' => 'https://assets.test/unsupported'],
                    ['type' => 'css'],
                ],
            ],
            'last' => ['active' => true, 'files' => [['type' => 'css', 'location' => 'https://assets.test/last.css']]],
        ],
    ]);
    $app['url']->forceRootUrl('https://dashboard.test');
    $app['url']->forceScheme('https');
    $views = $app['view'];
    $output = [];
    foreach (['css', 'js'] as $type) {
        foreach ($case['sections'] as $key => $content) {
            $views->startSection("plugins.$key", $content);
        }
        $html = $views->make('adminlte::plugins', ['type' => $type])->render();
        preg_match_all('/<(?:link|script)\b[^>]*>/', $html, $matches);
        $output[$type] = array_map(static fn ($tag) => preg_replace('/\s+>$/', '>', $tag), $matches[0]);
    }
    return $output;
}

/** Resolve core assets against an isolated public directory, not the checkout. */
function assets(array $case): array
{
    $app = oracleApp();
    $app['url']->forceRootUrl('https://dashboard.test');
    $app['url']->forceScheme('https');
    config(['adminlte.rtl.enabled' => $case['rtl'] ?? false]);
    foreach ($case['config'] as $key => $value) {
        config(["adminlte.assets.$key" => $value]);
    }
    $public = tempnam(sys_get_temp_dir(), 'layout-assets-');
    if ($public === false || ! unlink($public) || ! mkdir($public)) {
        throw new RuntimeException('Unable to allocate the asset directory');
    }
    $app->usePublicPath($public);
    $local = $public.'/vendor/adminlte/dist/css';
    try {
        if ($case['local_available']) {
            mkdir($local, 0755, true);
            file_put_contents("$local/adminlte.min.css", '/* fixture */');
        }
        return [
            'version' => \JeroenNoten\LaravelAdminLte\Assets\AdminLteVersion::get(),
            'css' => \JeroenNoten\LaravelAdminLte\Assets\AssetResolver::resolve('adminlte_css'),
        ];
    } finally {
        if ($case['local_available']) {
            unlink("$local/adminlte.min.css");
            foreach ([$local, dirname($local), dirname($local, 2), dirname($local, 3)] as $dir) {
                rmdir($dir);
            }
        }
        rmdir($public);
    }
}


/** Inspect the sign-in and password UI, without running any auth routes. */
function authView(array $case): array
{
    $app = oracleApp();
    config([
        'app.url' => 'https://dashboard.test',
        'session.driver' => 'array',
        'adminlte.use_route_url' => false,
        'adminlte.dashboard_url' => 'dashboard',
    ]);
    $app['url']->forceRootUrl('https://dashboard.test');
    $app['url']->forceScheme('https');
    $session = $app['session']->driver('array');
    $session->start();
    $session->put('_token', 'fixture-token');
    $app['request']->setLaravelSession($session);
    $app['view']->share('errors', new \Illuminate\Support\ViewErrorBag());
    $app['auth']->guard()->setUser(new \Illuminate\Auth\GenericUser(['id' => 1, 'email' => 'reader@example.test']));
    $app['router']->post('/password/confirm', static fn () => '')->name('password.confirm');
    $app['router']->post('/email/resend', static fn () => '')->name('verification.resend');
    $app['router']->getRoutes()->refreshNameLookups();
    $html = $app['view']->make('adminlte::auth.'.$case['mode'], [
        'token' => 'fixture-reset',
        'email' => 'reader@example.test',
    ])->render();

    $document = new DOMDocument();
    $document->loadHTML($html, LIBXML_NOERROR | LIBXML_NOWARNING | LIBXML_NONET);
    $form = $document->getElementsByTagName('form')->item(0);
    $inputs = [];
    foreach ($form?->getElementsByTagName('input') ?? [] as $input) {
        $inputs[] = [
            'name' => $input->getAttribute('name'),
            'type' => $input->getAttribute('type'),
        ];
    }
    return [
        'body' => $document->getElementsByTagName('body')->item(0)?->getAttribute('class'),
        'form' => $form === null ? null : [
            'action' => $form->getAttribute('action'),
            'method' => strtolower($form->getAttribute('method')),
            'inputs' => $inputs,
        ],
    ];
}
