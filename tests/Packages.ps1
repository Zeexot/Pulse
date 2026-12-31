$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot)
$version = (Get-Content Cargo.toml | Select-String '^version = "(.+)"$').Matches[0].Groups[1].Value
$full="Pulse-$version-Windows-x64-Setup.exe"
$lite="Pulse-$version-Windows-x64-NoBundledDriver.exe"
$names=@($full,$lite)
$lines=@(Get-Content dist/SHA256SUMS.txt)
if ($lines.Count -ne 2) {throw 'Expected two hashes'}
foreach ($name in $names) {
    $expected="$((Get-FileHash "dist/$name").Hash.ToLowerInvariant())  $name"
    if ($expected -cnotin $lines) {throw "Unexpected checksum for $name"}
}
foreach($file in 'stage/Pulse.exe','stage/sensor/PulseSensor.exe',"dist/$full","dist/$lite"){
    $metadata=(Get-Item $file).VersionInfo
    if($metadata.ProductName.Trim() -cne 'Pulse' -or $metadata.ProductVersion.Trim() -cne $version){
        throw "Unexpected metadata in $file"
    }
}
if ((Get-Item "dist/$full").Length -le (Get-Item "dist/$lite").Length) {throw 'Unexpected installer sizes'}
if ($env:GITHUB_REF_TYPE -eq 'tag' -and $env:GITHUB_REF_NAME -cne "v$version"){throw 'Git tag must match Cargo.toml'}
Get-Content dist/SHA256SUMS.txt
