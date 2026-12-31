#Requires -RunAsAdministrator
# build and install sept compiler for Windows by MicroSlop

ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

cargo build --release
if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }

$bin = Join-Path $env:ProgramFiles 'Sept\bin'
New-Item -ItemType Directory -Force $bin | Out-Null
Copy-Item 'target\release\septc.exe' $bin -Force
Write-Host "installed $bin\septc.exe"

# add to the system PATH once, keeping %VARIABLES% unexpanded
$key = 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment'
$path = (Get-Item $key).GetValue('Path', '', 'DoNotExpandEnvironmentNames')
if (($path -split ';') -notcontains $bin) {
    Set-ItemProperty $key -Name Path -Value ($path.TrimEnd(';') + ';' + $bin) -Type ExpandString
    # Setting then clearing a dummy variable tells Windows the environment changed
    [Environment]::SetEnvironmentVariable('SEPT_REFRESH', '1', 'User')
    [Environment]::SetEnvironmentVariable('SEPT_REFRESH', $null, 'User')
    Write-Host 'Added to PATH. Open a new terminal to use septc.'
}
