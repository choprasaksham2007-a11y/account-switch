# Runs under Windows PowerShell on the disposable Actions VM to use its Appx module.
# Official offline distribution: https://learn.chatgpt.com/docs/enterprise/windows-deployment
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Use a new GitHub-hosted test VM. Do not run on a developer workstation.'
}
if (Test-Path -LiteralPath (Join-Path $env:USERPROFILE '.codex\auth.json')) {
    throw 'The test VM must have no provider login.'
}
$file = Join-Path $env:RUNNER_TEMP 'ChatGPT-x64.msix'
$uri = 'https://persistent.oaistatic.com/codex-app-prod/ChatGPT-x64.msix'
Invoke-WebRequest -UseBasicParsing -Uri $uri -OutFile $file -TimeoutSec 300

# Restrict the package identity before the OS validates and registers the signed MSIX.
Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive = [IO.Compression.ZipFile]::OpenRead($file)
try {
    $reader = [IO.StreamReader]::new($archive.GetEntry('AppxManifest.xml').Open())
    try { [xml]$manifest = $reader.ReadToEnd() } finally { $reader.Dispose() }
    $identity = $manifest.Package.Identity
    if ($identity.Name -ne 'OpenAI.Codex' -or $identity.Publisher -ne 'CN=50BDFD77-8903-4850-9FFE-6E8522F64D5B') {
        throw 'The download does not have the expected Codex package identity.'
    }
} finally { $archive.Dispose() }
Add-AppxPackage -Path $file
$pkg = Get-AppxPackage -Name OpenAI.Codex
if ($pkg.PackageFamilyName -ne 'OpenAI.Codex_2p2nqsd0c76g0') { throw 'Codex package registration failed.' }
Write-Host "Registered $($pkg.PackageFullName). No sign-in is required."
Start-Process -FilePath "$env:SystemRoot\explorer.exe" -ArgumentList "shell:AppsFolder\$($pkg.PackageFamilyName)!App"
$deadline = [DateTime]::UtcNow.AddSeconds(75)
do {
    Start-Sleep -Seconds 2
    $app = Get-Process -Name 'ChatGPT','Codex' -ErrorAction SilentlyContinue |
        Where-Object { $_.MainWindowHandle -ne 0 -and $_.Path -like "$($pkg.InstallLocation)\*" } |
        Select-Object -First 1
} until ($app -or [DateTime]::UtcNow -ge $deadline)
if (!$app) { throw 'Codex did not create a desktop window on this hosted runner.' }
$shell = New-Object -ComObject WScript.Shell
$null = $shell.AppActivate($app.Id)
Write-Host 'Codex opened on the test VM. No profile was added.'
