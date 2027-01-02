# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

# Runs check-msi.ts on a runner as a new user without the rights of an administrator, in a home folder of its own, on what
# msi.yml put in the folder $From. The user lives as long as the runner.
param([Parameter(Mandatory)][string]$From)
$ErrorActionPreference = 'Stop'
# Where that user may read.
$shared = "$env:SystemDrive\gasho-check"
New-Item -ItemType Directory $shared | Out-Null
Copy-Item -Recurse $From "$shared\files"
Copy-Item -Recurse scripts "$shared\scripts"
Copy-Item package.json $shared -ErrorAction SilentlyContinue
Set-Content "$shared\run.ps1" @"
`$ErrorActionPreference = 'Stop'
# What the process that started this left is another user's.
foreach (`$v in 'USERPROFILE', 'HOME', 'LOCALAPPDATA', 'APPDATA', 'TEMP', 'TMP', 'HOMEPATH') { Remove-Item "Env:`$v" -ErrorAction SilentlyContinue }
`$home_ = [Environment]::GetFolderPath('UserProfile')
`$env:USERPROFILE = `$home_
`$env:LOCALAPPDATA = "`$home_\AppData\Local"
`$env:APPDATA = "`$home_\AppData\Roaming"
`$env:TEMP = `$env:TMP = "`$home_\AppData\Local\Temp"
if ((whoami /groups) -match 'S-1-5-32-544') { throw 'this user is an administrator' }
New-Item -ItemType Directory -Force `$env:TEMP | Out-Null
node '$shared\scripts\check-msi.ts' '$shared\files'
if (`$LASTEXITCODE -ne 0) {
    Get-Content "`$env:LOCALAPPDATA\gasho\daemon\gasho-daemon.log" -Tail 120 -ErrorAction SilentlyContinue
    throw 'check-msi.ts failed'
}
"@
$password = ConvertTo-SecureString ('Aa1!' + [guid]::NewGuid().ToString('N')) -AsPlainText -Force
New-LocalUser -Name gasho-check -Password $password | Out-Null
$as = [pscredential]::new('gasho-check', $password)
# The output of another user's process is read from files: it has no console of this one's.
$out = "$env:RUNNER_TEMP\check.out"; $err = "$env:RUNNER_TEMP\check.err"
$p = Start-Process pwsh -Credential $as -LoadUserProfile -WorkingDirectory $shared -PassThru -RedirectStandardOutput $out -RedirectStandardError $err `
    -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-Command', "& '$shared\run.ps1'; if (-not `$?) { exit 1 }"
$null = $p.Handle
# Before the time of CI's step is over, which would show nothing of what it said.
if (-not $p.WaitForExit(25 * 60000)) { Stop-Process -Id $p.Id -Force; 'it took more than 25 minutes' }
Get-Content $out, $err -ErrorAction SilentlyContinue
if ($p.ExitCode -ne 0) { throw "the checks ended with $($p.ExitCode)" }
