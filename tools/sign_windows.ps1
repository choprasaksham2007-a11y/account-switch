# Publisher-only preparation. Never invoked by the private build or installer.
# Uses a local copy and the certificate in the publisher's own signing store.
[CmdletBinding(SupportsShouldProcess)]
param(
    [Parameter(Mandatory=$true)][string]$Setup,
    [Parameter(Mandatory=$true)][string]$OutputFolder,
    [Parameter(Mandatory=$true)][ValidatePattern('^[a-fA-F0-9]{40}$')][string]$Thumbprint,
    [Parameter(Mandatory=$true)][uri]$TimestampUrl,
    [Parameter(Mandatory=$true)][string]$SignTool
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$inputFile = Get-Item -LiteralPath $Setup -ErrorAction Stop
if ($inputFile.PSIsContainer -or $inputFile.Name -cnotin @('Account-Switch-Setup.exe','Account-Switch-Desktop.exe')) {
    throw 'Choose Account-Switch-Setup.exe or Account-Switch-Desktop.exe from the paired Windows build.'
}
if (!$TimestampUrl.IsAbsoluteUri -or $TimestampUrl.Scheme -ne 'https' -or $TimestampUrl.UserInfo -or $TimestampUrl.Fragment) {
    throw 'Use the trusted HTTPS RFC 3161 endpoint from the certificate issuer.'
}
$tool = (Get-Item -LiteralPath $SignTool -ErrorAction Stop).FullName
$toolSignature = Get-AuthenticodeSignature -LiteralPath $tool
if ($toolSignature.Status -ne 'Valid' -or $toolSignature.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation,') {
    throw 'Use the signed Microsoft SignTool executable installed by the Windows SDK.'
}
$destination = [System.IO.Path]::GetFullPath((Join-Path -Path $OutputFolder -ChildPath $inputFile.Name))
if (Test-Path -LiteralPath $destination) {
    throw 'Use an empty destination folder for the signed file.'
}
if (!$PSCmdlet.ShouldProcess($destination, 'Sign and timestamp a copy of the Windows executable')) {return}
[System.IO.Directory]::CreateDirectory([System.IO.Path]::GetDirectoryName($destination)) | Out-Null
[System.IO.File]::Copy($inputFile.FullName, $destination, $false)
& $tool sign /sha1 $Thumbprint /fd SHA256 /tr $TimestampUrl.AbsoluteUri /td SHA256 /d 'Codex and Antigravity Account Switcher' $destination
if ($LASTEXITCODE -ne 0) {throw 'Signing or timestamping failed. Do not distribute this file.'}
& $tool verify /pa /tw /v $destination
if ($LASTEXITCODE -ne 0) {throw 'Signature verification failed.'}
$sig = Get-AuthenticodeSignature -LiteralPath $destination
if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Thumbprint -ne $Thumbprint -or !$sig.TimeStamperCertificate) {
    throw 'Publisher or timestamp mismatch. Do not distribute this file.'
}
Get-FileHash -LiteralPath $destination -Algorithm SHA256
