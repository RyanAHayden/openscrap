# F95a: the silent install, --version and silent uninstall as a new user without admin rights, who is removed at the end.
Add-Type -AssemblyName System.Web
$pw = [System.Web.Security.Membership]::GeneratePassword(24, 6)
$sec = ConvertTo-SecureString $pw -AsPlainText -Force
New-LocalUser f95a -Password $sec | Out-Null
Add-LocalGroupMember -SID S-1-5-32-545 -Member f95a
icacls C:\f95a /grant 'f95a:(OI)(CI)M' | Out-Null
Set-Content C:\f95a\as.cmd @'
cd /d C:\f95a
whoami /groups | findstr /c:"S-1-5-32-544" /c:"Mandatory Level" > plain.txt
start /wait setup.exe /S
echo install exit %errorlevel% >> plain.txt
"%USERPROFILE%\AppData\Local\Programs\openscrap\openscrap.exe" --version >> plain.txt 2>&1
reg query HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\openscrap /v InstallLocation >> plain.txt
"%USERPROFILE%\AppData\Local\Programs\openscrap\uninstall.exe" /S _?=%USERPROFILE%\AppData\Local\Programs\openscrap
echo uninstall exit %errorlevel% >> plain.txt
dir /b /s "%USERPROFILE%\AppData\Local\Programs" >> plain.txt 2>&1
reg query HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\openscrap >> plain.txt 2>&1
'@
$cred = New-Object System.Management.Automation.PSCredential('f95a', $sec)
$p = Start-Process cmd.exe '/c C:\f95a\as.cmd' -Credential $cred -LoadUserProfile -WorkingDirectory C:\f95a -PassThru
$p.WaitForExit(120000) | Out-Null
Copy-Item C:\f95a\plain.txt C:\f95a\log.txt
Start-Sleep 3
Get-CimInstance Win32_UserProfile | Where-Object LocalPath -like '*\f95a*' | Remove-CimInstance
Remove-LocalUser f95a
Add-Content C:\f95a\log.txt "user removed: $(-not (Get-LocalUser f95a -ErrorAction SilentlyContinue)), profile left: $(Test-Path C:\Users\f95a)"
Set-Content C:\f95a\done.txt done
