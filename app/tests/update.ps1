# Updates a real copy of Side-eye from one version to the next, and checks that a version which cannot start is undone.
# For the pipeline's own PC: it opens the app and edits the source while it builds.
$ErrorActionPreference = 'Stop'
if (-not $env:CI) { throw 'This opens the app on screen and edits the source. It is meant for GitHub Actions.' }
$app = Split-Path $PSScriptRoot
$work = New-Item -ItemType Directory (Join-Path $env:RUNNER_TEMP "update-$PID")
Set-Location $app
$env:SIDE_EYE_RELEASE = '1'
$env:SIDE_EYE_UPDATE_URL = 'http://127.0.0.1:8765'
$env:CARGO_PROFILE_RELEASE_LTO = 'off'
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '16'

function Build($version, [switch]$broken) {
    $toml = Get-Content Cargo.toml -Raw; $main = Get-Content src/main.rs -Raw
    ([regex]'(?m)^version = ".*"').Replace($toml, "version = `"$version`"", 1) | Set-Content Cargo.toml -NoNewline
    if ($broken) {
        $line = 'if let Some(code) = update::asked() { std::process::exit(code) }'
        if (-not $main.Contains($line)) { throw 'main.rs changed: the broken copy cannot be made' }
        $main.Replace($line, "$line`n    std::process::exit(9);") | Set-Content src/main.rs -NoNewline
    }
    cargo build --release; $ok = $LASTEXITCODE -eq 0
    $toml | Set-Content Cargo.toml -NoNewline; $main | Set-Content src/main.rs -NoNewline
    if (-not $ok) { throw "version $version did not build" }
    Copy-Item target/release/side-eye.exe "$work/$version.exe"
}
function Sum($file) { (Get-FileHash $file -Algorithm SHA256).Hash }
function Serve($name, $port, $version) {
    $site = "$work/site-$name"
    New-Item -ItemType Directory "$site/latest/download", "$site/download/v$version" | Out-Null
    Copy-Item "$work/$version.exe" "$site/download/v$version/side-eye.exe"
    "$version $(Sum "$work/$version.exe")" | Set-Content "$site/latest/download/latest.txt"
    Start-Process python "-m http.server $port --bind 127.0.0.1 --directory `"$site`"" -PassThru -WindowStyle Hidden
}
function Install($name, $port) {
    $home_ = (New-Item -ItemType Directory "$work/$name").FullName
    # the same program, told to look at its own shelf
    $bytes = [IO.File]::ReadAllBytes("$work/1.0.1.exe"); $text = [Text.Encoding]::Latin1.GetString($bytes)
    if (-not $text.Contains('http://127.0.0.1:8765')) { throw 'the address is not in the program' }
    [IO.File]::WriteAllBytes("$home_/side-eye.exe", [Text.Encoding]::Latin1.GetBytes($text.Replace('http://127.0.0.1:8765', "http://127.0.0.1:$port")))
    $env:SIDE_EYE_DATA = "$home_/side-eye.db"
    # the first opening makes the data file; then answer the welcome screen, which would hold an update back
    $p = Start-Process "$home_/side-eye.exe" '--quiet' -PassThru; Start-Sleep 5; Stop-Process $p
    Sql $home_ "INSERT INTO setting VALUES('welcomed','1') ON CONFLICT(key) DO UPDATE SET value='1'" | Out-Null
    Start-Process "$home_/side-eye.exe" '--quiet'
    $home_
}
function Sql($home_, $q) { python -c "import sqlite3,sys; c=sqlite3.connect(sys.argv[1],timeout=10); r=c.execute(sys.argv[2]).fetchone(); c.commit(); print(r[0] if r else '')" "$home_/side-eye.db" $q }
function Running($home_) { @(Get-Process side-eye* -ErrorAction SilentlyContinue | Where-Object { $_.Path -and (Split-Path $_.Path) -eq $home_ }).Count }
function WaitFor($what, [scriptblock]$test) {
    for ($i = 0; $i -lt 240; $i++) { if (& $test) { Write-Host "ok: $what"; return }; Start-Sleep 1 }
    Get-ChildItem $work -Recurse -File | Select-Object FullName, Length | Format-Table -AutoSize -Wrap | Out-Host
    Get-ChildItem $work -Recurse -Filter side-eye.log | Get-Content | Out-Host
    throw "never happened: $what"
}

Build '1.0.1'; Build '1.1.1'; Build '1.2.1' -broken
$servers = @((Serve 'good' 8766 '1.1.1'), (Serve 'bad' 8767 '1.2.1'))
try {
    $good = Install 'good' 8766; $bad = Install 'bad' 8767
    $before = Sum "$bad/side-eye.exe"
    WaitFor 'the newer version took over' { (Sum "$good/side-eye.exe") -eq (Sum "$work/1.1.1.exe") }
    WaitFor 'the broken version was tried' { (Sql $bad "SELECT value FROM setting WHERE key='skip_update'") -eq '1.2.1' }
    WaitFor 'the working version came back' { (Sum "$bad/side-eye.exe") -eq $before -and -not (Test-Path "$bad/side-eye.new.exe") }
    Start-Sleep 20
    foreach ($h in $good, $bad) { if ((Running $h) -ne 1) { throw "$(Running $h) copies are running in $h" } }
    if ((Sql $good 'PRAGMA quick_check') -ne 'ok') { throw 'the data file was damaged' }
    Write-Host 'ok: one copy of each is running, and the data file is sound'
} finally {
    Get-Process side-eye* -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$work*" } | Stop-Process -Force
    $servers | Stop-Process -Force
}
