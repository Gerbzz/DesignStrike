param(
    [switch]$CaptureScreenshots,
    [string]$TargetDir = 'C:\Dev\cargo-target\impeccable-DesignStrike',
    [int]$BuildJobs = 2
)

$ErrorActionPreference = 'Stop'
$RepoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $RepoRoot

$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$env:CARGO_TARGET_DIR = $TargetDir
$env:CARGO_BUILD_JOBS = "$BuildJobs"

Write-Host "==> [1/4] Engine list & link tests"
cargo test -p designcraft-engine --lib -- --nocapture cmd::lists links::tests::project_links_are_owned_by_the_fork
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "==> [2/4] UI contrast, Start Screen, Chrome, Help, Dialogs, and E2E Impeccable smoke tests"
cargo test -p designcraft-ui-egui --lib -- --nocapture appearance::tests chrome::start_screen::tests menus::tests::start_screen menus::tests::help_links dialogs::successor_dialog_tests a_narrow_window_scrolls_the_app_bar a_wide_window_does_not_scroll_the_bars the_app_bar_does_not_scroll_at_115_percent the_empty_mac_title_bar_zooms_and_moves_the_window the_mac_app_bar_centres_and_clears_the_traffic_lights the_mac_window_is_not_movable_on_the_title_bar_controls
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo test -p designcraft-ui-egui --test e2e_impeccable_smoke -- --nocapture
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "==> [3/4] CLI round-trip smoke (sample -> save .designcraft -> export PDF/X-4, PNG, IDML, EPUB -> validate-pdf -> reopen .designcraft & .idml)"
cargo build -p designcraft-cli
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$Cli = Join-Path $TargetDir 'debug\designcraft-cli.exe'
if (-not (Test-Path $Cli)) { throw "Missing CLI binary at $Cli" }

$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("designstrike-e2e-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $TmpDir | Out-Null
try {
    & $Cli --version
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    $DocFile = Join-Path $TmpDir 'smoke.designcraft'
    $PdfFile = Join-Path $TmpDir 'smoke.pdf'
    $PngFile = Join-Path $TmpDir 'smoke.png'
    $IdmlFile = Join-Path $TmpDir 'smoke.idml'
    $EpubFile = Join-Path $TmpDir 'smoke.epub'
    $ReopenPdf = Join-Path $TmpDir 'reopen.pdf'
    $IdmlPng = Join-Path $TmpDir 'idml-reimport.png'

    $PdfOptsJson = '{\"preset\":\"PDF/X-4\"}'
    & $Cli run --sample --export $DocFile --pdf-options $PdfOptsJson --export $PdfFile --page 0 --scale 2 --export $PngFile --export $IdmlFile --export $EpubFile
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & $Cli validate-pdf $PdfFile --standard x4
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & $Cli run --in $DocFile --export $ReopenPdf
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & $Cli run --in $IdmlFile --page 0 --scale 1 --export $IdmlPng
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    foreach ($f in @($DocFile, $PdfFile, $PngFile, $IdmlFile, $EpubFile, $ReopenPdf, $IdmlPng)) {
        if (-not (Test-Path $f) -or (Get-Item $f).Length -lt 64) {
            throw "Expected valid non-empty artifact: $f"
        }
    }
    Write-Host "CLI smoke artifacts verified: .designcraft, PDF/X-4 (validated), .png, .idml (reimported), .epub, reopened .pdf"
} finally {
    Remove-Item -Path $TmpDir -Recurse -Force -ErrorAction SilentlyContinue
}

if ($CaptureScreenshots) {
    Write-Host "==> [4/4] Capturing fresh headless wgpu screenshots via ui_shot"
    $ShotDir = Join-Path $RepoRoot 'docs\screenshots'
    New-Item -ItemType Directory -Force -Path $ShotDir | Out-Null
    $Script1440 = Join-Path ([System.IO.Path]::GetTempPath()) ("designstrike-shot-1440-" + [guid]::NewGuid().ToString('N') + ".jsonl")
    $Script1024 = Join-Path ([System.IO.Path]::GetTempPath()) ("designstrike-shot-1024-" + [guid]::NewGuid().ToString('N') + ".jsonl")
    try {
        $Utf8NoBom = New-Object System.Text.UTF8Encoding($false)
        [System.IO.File]::WriteAllLines($Script1440, [string[]]@(
            '{"empty": true, "width": 1440, "height": 900, "scale": 2.0}',
            '{"steps": 6}',
            ('{"shot": "' + ((Join-Path $ShotDir 'welcome-dark-1440.png') -replace '\\', '/') + '"}'),
            '{"method": "ui.click", "params": {"x": 448, "y": 185}}',
            '{"steps": 4}',
            ('{"shot": "' + ((Join-Path $ShotDir 'welcome-japanese-1440.png') -replace '\\', '/') + '"}'),
            '{"method": "ui.click", "params": {"x": 328, "y": 185}}',
            '{"method": "engine.execute", "params": {"command": "window.brightness", "params": {"brightness": "light"}}}',
            '{"steps": 4}',
            ('{"shot": "' + ((Join-Path $ShotDir 'welcome-light-1440.png') -replace '\\', '/') + '"}'),
            '{"method": "engine.execute", "params": {"command": "window.brightness", "params": {"brightness": "mediumDark"}}}',
            '{"method": "engine.execute", "params": {"command": "file.newSample", "params": {}}}',
            '{"steps": 14}',
            '{"method": "engine.execute", "params": {"command": "view.goToPage", "params": {"page": 2}}}',
            '{"method": "engine.execute", "params": {"command": "view.fitSpread", "params": {}}}',
            '{"method": "engine.execute", "params": {"command": "selection.set", "params": {"ids": [41]}}}',
            '{"steps": 10}',
            ('{"shot": "' + ((Join-Path $ShotDir 'workspace-dark-1440.png') -replace '\\', '/') + '"}'),
            '{"method": "engine.execute", "params": {"command": "window.brightness", "params": {"brightness": "light"}}}',
            '{"steps": 6}',
            ('{"shot": "' + ((Join-Path $ShotDir 'workspace-light-1440.png') -replace '\\', '/') + '"}'),
            '{"method": "engine.execute", "params": {"command": "window.brightness", "params": {"brightness": "mediumLight"}}}',
            '{"steps": 6}',
            ('{"shot": "' + ((Join-Path $ShotDir 'workspace-medium-light-1440.png') -replace '\\', '/') + '"}'),
            '{"method": "engine.execute", "params": {"command": "window.brightness", "params": {"brightness": "highContrast"}}}',
            '{"steps": 6}',
            ('{"shot": "' + ((Join-Path $ShotDir 'workspace-high-contrast-1440.png') -replace '\\', '/') + '"}'),
            '{"method": "engine.execute", "params": {"command": "window.brightness", "params": {"brightness": "mediumDark"}}}',
            '{"method": "engine.execute", "params": {"command": "text.select", "params": {"story": 42, "anchor": 1, "focus": 31}}}',
            '{"steps": 8}',
            ('{"shot": "' + ((Join-Path $ShotDir 'live-edit-dark-1440.png') -replace '\\', '/') + '"}'),
            '{"method": "engine.execute", "params": {"command": "selection.set", "params": {"ids": []}}}',
            '{"method": "engine.execute", "params": {"command": "app.preferences", "params": {"section": "interface"}}}',
            '{"steps": 6}',
            ('{"shot": "' + ((Join-Path $ShotDir 'preferences-dark-1440.png') -replace '\\', '/') + '"}'),
            '{"method": "ui.dialog.cancel", "params": {}}',
            '{"steps": 4}',
            '{"method": "engine.execute", "params": {"command": "help.about", "params": {"open": true}}}',
            '{"steps": 6}',
            ('{"shot": "' + ((Join-Path $ShotDir 'about-dark-1440.png') -replace '\\', '/') + '"}')
        ), $Utf8NoBom)
        cargo run -p designcraft-ui-egui --example ui_shot -- $Script1440
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

        [System.IO.File]::WriteAllLines($Script1024, [string[]]@(
            '{"empty": false, "width": 1024, "height": 768, "scale": 1.0}',
            '{"steps": 14}',
            '{"method": "engine.execute", "params": {"command": "view.goToPage", "params": {"page": 2}}}',
            '{"method": "engine.execute", "params": {"command": "view.fitSpread", "params": {}}}',
            '{"method": "engine.execute", "params": {"command": "selection.set", "params": {"ids": [41]}}}',
            '{"steps": 10}',
            ('{"shot": "' + ((Join-Path $ShotDir 'workspace-compact-1024.png') -replace '\\', '/') + '"}')
        ), $Utf8NoBom)
        cargo run -p designcraft-ui-egui --example ui_shot -- $Script1024
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    } finally {
        Remove-Item -Path $Script1440,$Script1024 -Force -ErrorAction SilentlyContinue
    }
} else {
    Write-Host "==> [4/4] Skipping screenshot capture (pass -CaptureScreenshots to regenerate docs/screenshots/)"
}

Write-Host "ALL DESIGNSTRIKE E2E SMOKE CHECKS PASSED."
