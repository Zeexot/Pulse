# Run in PowerShell 7 from a clean checkout.
param([switch]$Smoke,[switch]$Offline,[switch]$AlsoWithoutDriver)
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
if ($Offline) {$env:CARGO_NET_OFFLINE='true'}
function Confirm-Exit { if($LASTEXITCODE -ne 0){throw "Command failed ($LASTEXITCODE)"} }
function Get-PinnedFile($name,$url,$hash){
    if(!(Test-Path "cache\$name")){
        if($Offline){throw "Missing cache\$name"}
        curl.exe --fail --location --retry 3 --silent --show-error $url -o "cache\$name"
        Confirm-Exit
    }
    if((Get-FileHash "cache\$name").Hash -ne $hash){throw "SHA256 mismatch for $name"}
}
New-Item -ItemType Directory -Force cache,dist | Out-Null
Get-PinnedFile lhm.zip https://github.com/LibreHardwareMonitor/LibreHardwareMonitor/releases/download/v0.9.6/LibreHardwareMonitor.zip 086d9f1b5a99e643edc2cfaaac16051685b551e4c5ac0b32a57c58c0e529c001
Get-PinnedFile PawnIO_setup.exe https://github.com/namazso/PawnIO.Setup/releases/download/2.2.0/PawnIO_setup.exe 1f519a22e47187f70a1379a48ca604981c4fcf694f4e65b734aaa74a9fba3032
$extract="cache\lhm-$([guid]::NewGuid())"
Expand-Archive cache\lhm.zip $extract
if(Test-Path stage){Move-Item -LiteralPath "$PSScriptRoot\stage" -Destination "$PSScriptRoot\cache\previous-$([guid]::NewGuid())"}
New-Item -ItemType Directory stage\sensor | Out-Null
Copy-Item LICENSE,README.txt,assets\Pulse.ico stage
Copy-Item licenses stage -Recurse
Get-ChildItem "$extract\*.dll" | Where-Object Name -Match '^(LibreHardwareMonitorLib|System\..+|Microsoft\.Bcl\..+|BlackSharp\.Core|HidSharp|RAMSPDToolkit-NDD|DiskInfoToolkit)\.dll$' | Copy-Item -Destination stage\sensor
Copy-Item "$extract\LibreHardwareMonitor.exe.config" stage\sensor\PulseSensor.exe.config
$csc="$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
& $csc /nologo /target:winexe /win32icon:assets\Pulse.ico /platform:x64 /optimize+ /out:stage\sensor\PulseSensor.exe /reference:stage\sensor\LibreHardwareMonitorLib.dll PulseSensor.cs
Confirm-Exit
& $csc /nologo /main:Tests /platform:x64 /out:cache\tests.exe /reference:stage\sensor\LibreHardwareMonitorLib.dll PulseSensor.cs tests\Sensors.cs
Confirm-Exit
& .\cache\tests.exe
Confirm-Exit
$env:CARGO_ENCODED_RUSTFLAGS=@('-C','target-feature=+crt-static','--remap-path-prefix',"$HOME=/build") -join [char]31
cargo build --release --locked
Confirm-Exit
cargo test --release --locked
Confirm-Exit
$meta=cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json
Confirm-Exit
Copy-Item "$($meta.target_directory)\release\pulse.exe" stage\Pulse.exe
$notices=foreach($pkg in $meta.packages){
    if(!$pkg.source){continue}
    "$($pkg.name) $($pkg.version) | $($pkg.license) | $($pkg.repository)"
    $dir=Split-Path $pkg.manifest_path
    $files=Get-ChildItem "$dir\*" -File | Where-Object Name -Match '^(LICEN[CS]E|COPYING|NOTICE)'
    if($pkg.name -eq 'epaint_default_fonts'){$files=Get-ChildItem "$dir\fonts\*.txt"}
    foreach($file in $files){Get-Content $file.FullName -Raw}
}
$notices | Set-Content stage\licenses\Rust-notices.txt -Encoding utf8
$iscc=@("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe","${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe") | Where-Object {Test-Path $_} | Select-Object -First 1
if(!$iscc){$iscc=(Get-Command ISCC.exe).Source}
& $iscc /Qp installer\Pulse.iss
Confirm-Exit
if($Smoke){& $iscc /Qp /DSmoke installer\Pulse.iss; Confirm-Exit}
$names=@('Pulse-1.0.1-Windows-x64-Setup.exe')
if($AlsoWithoutDriver){
    & $iscc /Qp /DNoBundledDriver installer\Pulse.iss
    Confirm-Exit
    $names+='Pulse-1.0.1-Windows-x64-NoBundledDriver.exe'
}
$checksums=foreach($name in $names){
"$((Get-FileHash "dist\$name").Hash.ToLowerInvariant())  $name"
}
$checksums | Set-Content dist\SHA256SUMS.txt -Encoding ascii
