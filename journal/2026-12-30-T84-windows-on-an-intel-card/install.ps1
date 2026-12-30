$ProgressPreference='SilentlyContinue'; $ErrorActionPreference='Continue'
Start-Transcript C:\OEM\install.log
[Net.ServicePointManager]::SecurityProtocol='Tls12'
$r=Invoke-RestMethod https://api.github.com/repos/PowerShell/Win32-OpenSSH/releases/latest
$m=($r.assets | Where-Object name -match '^OpenSSH-Win64.*\.msi$' | Select-Object -First 1).browser_download_url
if ($m) {
  Invoke-WebRequest $m -OutFile C:\OEM\ssh.msi
  Start-Process msiexec.exe -ArgumentList '/i C:\OEM\ssh.msi /qn /norestart' -Wait
}
if (-not (Get-Service sshd -ErrorAction SilentlyContinue)) { Add-WindowsCapability -Online -Name OpenSSH.Server~~~~0.0.1.0 }
Set-Service sshd -StartupType Automatic; Start-Service sshd
$k='C:\ProgramData\ssh\administrators_authorized_keys'
Copy-Item C:\OEM\key.pub $k -Force
icacls $k /inheritance:r /grant '*S-1-5-32-544:F' /grant '*S-1-5-18:F'
$cfg='C:\ProgramData\ssh\sshd_config'
(Get-Content $cfg) -replace '^#?PasswordAuthentication.*','PasswordAuthentication no' | Set-Content $cfg -Encoding ascii
Restart-Service sshd
New-NetFirewallRule -Name ssh-any -DisplayName ssh-any -Direction Inbound -Protocol TCP -LocalPort 22 -Action Allow -Profile Any
Invoke-WebRequest https://www.python.org/ftp/python/3.12.8/python-3.12.8-amd64.exe -OutFile C:\OEM\py.exe
Start-Process C:\OEM\py.exe -ArgumentList '/quiet InstallAllUsers=1 PrependPath=1 Include_test=0' -Wait
& 'C:\Program Files\Python312\python.exe' -m pip install pillow
Restart-Service sshd
powercfg /change monitor-timeout-ac 0
powercfg /change standby-timeout-ac 0
'done' | Set-Content C:\OEM\ready.txt
Stop-Transcript
