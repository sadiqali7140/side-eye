# Installs Side-eye as a person would, looks for everything it should leave behind, and removes it again.
# For the pipeline's own PC: it changes the apps of the account it runs in.
$ErrorActionPreference = 'Stop'
if (-not $env:CI) { throw 'This installs and removes Side-eye for the account it runs in. It is meant for GitHub Actions.' }
Set-Location (Split-Path $PSScriptRoot)
$env:CARGO_PROFILE_RELEASE_LTO = 'off'; $env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '16'
Remove-Item Env:SIDE_EYE_DATA -ErrorAction SilentlyContinue
$version = ([regex]'(?m)^version = "(.*)"').Match((Get-Content Cargo.toml -Raw)).Groups[1].Value
cargo build --release; if ($LASTEXITCODE) { throw 'did not build' }
$out = "$env:RUNNER_TEMP\setup"
& "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" /Q "/DVersion=$version" "/O$out" installer\side-eye.iss; if ($LASTEXITCODE) { throw 'the installer did not build' }

$app = "$env:LOCALAPPDATA\Programs\Side-eye"; $exe = "$app\side-eye.exe"; $link = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Side-eye.lnk"
$apps = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Side-eye_is1'; $run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
function Check($what, $ok) { if (-not $ok) { throw "no: $what" }; Write-Host "ok: $what" }
function Setup { $p = Start-Process "$out\side-eye-setup.exe" "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /LOG=`"$out\log.txt`"" -PassThru; if (-not $p.WaitForExit(60000) -or $p.ExitCode) { Get-Content "$out\log.txt" -Tail 40; throw 'setup failed' } }

# a copy from before there was an installer, open and starting with Windows
$old = (New-Item -ItemType Directory "$env:RUNNER_TEMP\old copy").FullName; Copy-Item target\release\side-eye.exe $old
Set-ItemProperty $run 'Side-eye' "`"$old\side-eye.exe`" --quiet"
$before = Start-Process "$old\side-eye.exe" '--quiet' -PassThru; Start-Sleep 5
Setup
Check 'the open copy was closed' $before.HasExited
Check 'the program is in place' ((Get-FileHash $exe).Hash -eq (Get-FileHash target\release\side-eye.exe).Hash)
Check 'it is in the Start menu' (Test-Path $link)
Check 'it is in the list of apps' ((Get-ItemProperty $apps).DisplayVersion -eq $version)
Check 'the new copy starts with Windows' ((Get-ItemProperty $run).'Side-eye' -eq "`"$exe`" --quiet")

# after an update from inside the app, the list of apps has to follow
Set-ItemProperty $apps DisplayVersion '0.0.1'
Start-Process $exe '--quiet'; Start-Sleep 6
Check 'the list of apps shows the version that runs' ((Get-ItemProperty $apps).DisplayVersion -eq $version)
Setup
Check 'installing again over an open copy works' (Test-Path $exe)
Start-Process $exe '--quiet'; Start-Sleep 5

$data = "$env:LOCALAPPDATA\side-eye\side-eye.db"
Check 'there is history' (Test-Path $data)
$p = Start-Process "$app\unins000.exe" '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART' -PassThru; $p.WaitForExit(60000) | Out-Null
for ($i = 0; $i -lt 20 -and (Test-Path $app); $i++) { Start-Sleep 1 }
Check 'the program is gone' (-not (Test-Path $app))
Check 'nothing of it is running' (-not (Get-Process side-eye -ErrorAction SilentlyContinue))
Check 'the Start menu and the list of apps forgot it' (-not (Test-Path $link) -and -not (Test-Path $apps))
Check 'it no longer starts with Windows' (-not (Get-ItemProperty $run).'Side-eye')
Check 'the history was kept' (Test-Path $data)
