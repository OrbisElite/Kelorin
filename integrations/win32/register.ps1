# © Orbis Elite, Inc.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateSet('Register', 'Unregister')][string]$Action,
    [string]$ArtifactDirectory = (Join-Path $PSScriptRoot '../../build/desktop-win32')
)
$ErrorActionPreference = 'Stop'
if (-not [Environment]::Is64BitProcess) { throw 'Use a native 64-bit shell.' }
$artifacts = [IO.Path]::GetFullPath($ArtifactDirectory)
$classes = 'Software\Classes'
$handler = '{41852AC3-70F7-4C31-970F-296EE41A8260}'
$thumbnail = '{E357FCCD-A995-4576-B01F-234630154E96}'
$preview = '{8895B1C6-B41F-4C1C-A562-0D564250836F}'
$listPath = 'Software\Microsoft\Windows\CurrentVersion\PreviewHandlers'
$owner = 'Kelorin.DesktopIntegration.1'
$ownedKeys = @(
    "$classes\Kelorin.Source",
    "$classes\CLSID\$handler",
    "$classes\SystemFileAssociations\.kn\shellex\$thumbnail",
    "$classes\SystemFileAssociations\.kn\shellex\$preview"
)
$userRegistry = [Microsoft.Win32.Registry]::CurrentUser

function Set-Text([string]$Path, [string]$Name, [string]$Value) {
    $key = $userRegistry.CreateSubKey($Path)
    try { $key.SetValue($Name, $Value, [Microsoft.Win32.RegistryValueKind]::String) }
    finally { $key.Dispose() }
}

if ($Action -eq 'Register') {
    foreach ($file in @('KelorinSource.dll', 'KelorinViewer.exe', 'KelorinDocument.ico', 'KelorinSource.ico', 'KelorinDeveloper.ico')) {
        if (-not (Test-Path -LiteralPath (Join-Path $artifacts $file) -PathType Leaf)) {
            throw "Missing build artifact: $file"
        }
    }
    foreach ($path in $ownedKeys) {
        $key = [Microsoft.Win32.Registry]::ClassesRoot.OpenSubKey($path.Substring($classes.Length + 1))
        if ($null -ne $key) { $key.Dispose(); throw "Existing registration preserved: $path" }
    }
    $existingOffer = $userRegistry.OpenSubKey("$classes\.kn\OpenWithProgids")
    if ($null -ne $existingOffer) {
        try { if ($existingOffer.GetValueNames() -contains 'Kelorin.Source') { throw 'Existing viewer offering preserved.' } }
        finally { $existingOffer.Dispose() }
    }
    $list = $userRegistry.OpenSubKey($listPath)
    if ($null -ne $list) {
        try { if ($null -ne $list.GetValue($handler, $null)) { throw 'Existing preview listing preserved.' } }
        finally { $list.Dispose() }
    }
    # Mark each newly created, project-owned key so partial installations can be removed.
    foreach ($path in $ownedKeys) {
        Set-Text $path 'KelorinOwner' $owner
        Set-Text $path 'KelorinArtifacts' $artifacts
    }
    Set-Text "$classes\Kelorin.Source" '' 'KELORIN source file'
    Set-Text "$classes\Kelorin.Source\DefaultIcon" '' ('"' + (Join-Path $artifacts 'KelorinDocument.ico') + '",0')
    Set-Text "$classes\Kelorin.Source\shell\open\command" '' ('"' + (Join-Path $artifacts 'KelorinViewer.exe') + '" "%1"')
    Set-Text "$classes\Kelorin.Source\shellex\$thumbnail" '' $handler
    Set-Text "$classes\Kelorin.Source\shellex\$preview" '' $handler
    Set-Text "$classes\CLSID\$handler" '' 'KELORIN source preview'
    Set-Text "$classes\CLSID\$handler" 'AppID' '{6d2b5079-2f0b-48dd-ab7f-97cec514d30b}'
    Set-Text "$classes\CLSID\$handler\InprocServer32" '' (Join-Path $artifacts 'KelorinSource.dll')
    Set-Text "$classes\CLSID\$handler\InprocServer32" 'ThreadingModel' 'Apartment'
    Set-Text "$classes\SystemFileAssociations\.kn\shellex\$thumbnail" '' $handler
    Set-Text "$classes\SystemFileAssociations\.kn\shellex\$preview" '' $handler
    Set-Text $listPath $handler 'KELORIN source preview'
    # Offer a viewer without rewriting .kn defaults or the user's protected choice.
    Set-Text "$classes\.kn\OpenWithProgids" 'Kelorin.Source' ''
    Write-Output 'Registered for this user. Choose KELORIN Source Preview in Open With if desired; sign out/in to refresh shell caches.'
} else {
    # Validate every extant key before changing any registration.
    foreach ($path in $ownedKeys) {
        $key = $userRegistry.OpenSubKey($path)
        if ($null -eq $key) { continue }
        try {
            if ($key.GetValue('KelorinOwner') -ne $owner -or $key.GetValue('KelorinArtifacts') -ne $artifacts) {
                throw "Unowned registration preserved: $path"
            }
        } finally { $key.Dispose() }
    }
    $classKey = $userRegistry.OpenSubKey("$classes\Kelorin.Source")
    $owned = $null -ne $classKey
    if ($classKey) { $classKey.Dispose() }
    foreach ($path in $ownedKeys) { $userRegistry.DeleteSubKeyTree($path, $false) }
    if ($owned) {
        $list = $userRegistry.OpenSubKey($listPath, $true)
        if ($list) {
            try { if ($list.GetValue($handler) -eq 'KELORIN source preview') { $list.DeleteValue($handler, $false) } }
            finally { $list.Dispose() }
        }
        $openWith = $userRegistry.OpenSubKey("$classes\.kn\OpenWithProgids", $true)
        if ($openWith) {
            try { if ($openWith.GetValue('Kelorin.Source', $null) -eq '') { $openWith.DeleteValue('Kelorin.Source', $false) } }
            finally { $openWith.Dispose() }
        }
    }
    Write-Output 'Owned registration removed. Build artifacts and existing default-app choices were retained.'
}
