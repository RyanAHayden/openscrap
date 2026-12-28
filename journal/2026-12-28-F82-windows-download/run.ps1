# F82: unpacks the download in C:\f82, then starts it in the console session: as it is, without the DXC files, and as it is with nothing forced.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
Expand-Archive C:\f82\openscrap.zip C:\f82\with -Force
$app = (Get-ChildItem C:\f82\with -Directory).FullName
New-Item -ItemType Directory -Force C:\f82\without | Out-Null
Copy-Item "$app\openscrap.exe" C:\f82\without
Get-CimInstance Win32_VideoController | Format-List Name, AdapterCompatibility
Get-ChildItem $app -Recurse | Select-Object FullName, Length | Format-Table -AutoSize
$python = (Get-Command python).Source
$user = (Get-CimInstance Win32_ComputerSystem).UserName
foreach ($run in @(@('with', $app), @('without', 'C:\f82\without'), @('default', $app))) {
    $action = New-ScheduledTaskAction -Execute $python -Argument "C:\f82\ui.py $($run[1]) $($run[0])"
    $who = New-ScheduledTaskPrincipal -UserId $user -LogonType Interactive
    Register-ScheduledTask -TaskName f82 -Action $action -Principal $who -Force | Out-Null
    Start-ScheduledTask f82
    $end = (Get-Date).AddSeconds(120)
    while (-not (Test-Path "C:\f82\$($run[0]).done") -and (Get-Date) -lt $end) { Start-Sleep 2 }
    "== $($run[0])"
    Get-Content "C:\f82\$($run[0]).txt"
}
Unregister-ScheduledTask f82 -Confirm:$false
