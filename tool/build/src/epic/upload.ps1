# Epic Games Store, @PLATFORM@: @ID@ version @VERSION@. Written by `ignis build`.
#
# First set EPIC_CLIENT_ID and EPIC_CLIENT_SECRET (Developer Portal, Product Settings, BPT credentials).
# They belong to the upload tool; never put them into a file of the game.
#   .\upload-@PLATFORM@.ps1 <BuildPatchTool.exe>           shows the builds that Epic has already. Uploads nothing.
#   .\upload-@PLATFORM@.ps1 <BuildPatchTool.exe> upload    uploads this one to the Dev sandbox.
# No player gets anything from an upload: a person sets a build live in the Developer Portal.
param([string]$Tool, [string]$What = 'list')
$ErrorActionPreference = 'Stop'
function Stop-With($Code, $Text) { [Console]::Error.WriteLine($Text); exit $Code }
if (-not $Tool) { Get-Content $PSCommandPath | Select-Object -First 7; exit 2 }
foreach ($name in 'EPIC_CLIENT_ID', 'EPIC_CLIENT_SECRET') {
    if (-not [Environment]::GetEnvironmentVariable($name)) { Stop-With 2 "$name is not set" }
}
$root = Join-Path (Split-Path -Parent $PSScriptRoot) '@PLATFORM@'
$cloud = Join-Path $PSScriptRoot 'cloud-@PLATFORM@'
$ids = '-OrganizationId="@ORGANIZATION@" -ProductId="@PRODUCT@" -ArtifactId="@ARTIFACT@"'
$ids += " -ClientId=`"$env:EPIC_CLIENT_ID`" -ClientSecretEnvVar=`"EPIC_CLIENT_SECRET`""
# One line of text, so that the tool sees the quotes exactly as Epic's pages show them.
function Invoke-Tool($Line) {
    $p = Start-Process -FilePath $Tool -ArgumentList $Line -NoNewWindow -Wait -PassThru
    if ($p.ExitCode -ne 0) { exit $p.ExitCode }
}
if ($What -ceq 'list') { Invoke-Tool "$ids -mode=ListBinaries"; exit 0 }
if ($What -cne 'upload') { Stop-With 2 'the second word is "upload" or nothing' }
if (-not (Test-Path -PathType Leaf "$root\@PROGRAM@")) {
    Stop-With 1 "$root\@PROGRAM@ is missing: compile the launcher first (launcher-src\NEXT-STEPS.txt)"
}
if (Test-Path $cloud) { Remove-Item -Recurse -Force $cloud }
Invoke-Tool ("$ids -mode=UploadBinary -BuildRoot=`"$root`" -CloudDir=`"$cloud`" -BuildVersion=`"@BUILD@`"" +
    " -AppLaunch=`"@PROGRAM@`" -AppArgs=`"`" -FileIgnoreList=`"$PSScriptRoot\leave-out.txt`"")
if (Test-Path $cloud) { Remove-Item -Recurse -Force $cloud }
