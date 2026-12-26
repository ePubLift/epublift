# Make the Microsoft Store package (MSIX) from the released Windows program.
# Run on Windows with the Windows SDK (GitHub's windows-latest has it):
#
#   ./epublift-gui/windows/package.ps1 -Exe ePubLift.exe -Version 0.13.0 -Out dist
#
# It makes a TEST package, unsigned, which Windows 11 installs with
# `Add-AppxPackage -AllowUnsigned` (README.md). With -Store it makes the one to
# upload in Partner Center; the Store signs it itself.
param(
    [Parameter(Mandatory)] [string] $Exe,
    [Parameter(Mandatory)] [string] $Version,
    [Parameter(Mandatory)] [string] $Out,
    [switch] $Store
)
$ErrorActionPreference = "Stop"

if ($Version -notmatch '^(\d+)\.(\d+)\.(\d+)$') {
    throw "a package version has numbers only (X.Y.Z), not '$Version'"
}
$major = [int]$Matches[1]
if ($Store) {
    if ($major -eq 0) { throw "the Store takes no version that starts with 0 ($Version)" }
    # Partner Center, Product identity. Not secret: every installed package
    # shows them. Never change them: they are what makes an update an update.
    $Name = "BarisKayadelen.ePubLift"
    $Publisher = "CN=04F4D679-A245-40BF-A6D4-78001A65F903"
    $PublisherName = "Baris Kayadelen"
}
else {
    $Name = "ePubLift.Test"
    # The OID marks a package as unsigned; Windows never takes one for a
    # signed package.
    $Publisher = "CN=ePubLift Test, OID.2.25.311729368913984317654407730594956997722=1"
    $PublisherName = "ePubLift (test)"
}

# makeappx and makepri: the newest Windows SDK's.
function Tool([string] $file) {
    $kits = "${env:ProgramFiles(x86)}\Windows Kits\10\bin"
    $t = Get-ChildItem "$kits\10.*\x64\$file" |
        Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
    if (-not $t) { throw "$file not found under $kits" }
    $t.FullName
}
function Run([string] $tool, [string[]] $arguments) {
    & $tool @arguments
    if ($LASTEXITCODE -ne 0) { throw "$tool failed ($LASTEXITCODE)" }
}

New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$work = Join-Path ([IO.Path]::GetTempPath()) "epublift-msix-$PID"
$root = Join-Path $work "package"
New-Item -ItemType Directory $root | Out-Null
try {
    Copy-Item $Exe (Join-Path $root "ePubLift.exe")
    Copy-Item (Join-Path $PSScriptRoot "Assets") $root -Recurse
    Copy-Item (Join-Path $PSScriptRoot "../../LICENSE") $root

    $xml = Get-Content (Join-Path $PSScriptRoot "AppxManifest.xml") -Raw
    $values = @{
        "@NAME@" = $Name; "@PUBLISHER@" = $Publisher
        "@PUBLISHER_NAME@" = $PublisherName; "@VERSION@" = "$Version.0"
    }
    foreach ($k in $values.Keys) {
        $xml = $xml.Replace($k, [Security.SecurityElement]::Escape($values[$k]))
    }
    $manifest = Join-Path $root "AppxManifest.xml"
    [IO.File]::WriteAllText($manifest, $xml)

    # The index of the icon sizes (resources.pri).
    $config = Join-Path $work "priconfig.xml"
    Run (Tool "makepri.exe") @("createconfig", "/cf", $config, "/dq", "en-US", "/o")
    # All sizes in the one index: by default the 200% and 400% ones go to
    # indexes for separate resource packages, which nothing would read here.
    [xml]$c = Get-Content $config -Raw
    foreach ($n in @($c.SelectNodes("//packaging"))) { [void]$n.ParentNode.RemoveChild($n) }
    $c.Save($config)
    Run (Tool "makepri.exe") @("new", "/pr", $root, "/cf", $config, "/mn", $manifest,
        "/of", (Join-Path $root "resources.pri"), "/o")

    if (Get-ChildItem $root -Filter "resources.*.pri") { throw "the icon index was split" }

    $suffix = if ($Store) { "store" } else { "test" }
    $msix = Join-Path $Out "ePubLift-$Version-windows-x64-$suffix.msix"
    # makeappx checks the manifest against its schema.
    Run (Tool "makeappx.exe") @("pack", "/d", $root, "/p", $msix, "/o")
    Write-Output $msix
}
finally {
    Remove-Item $work -Recurse -Force
}
