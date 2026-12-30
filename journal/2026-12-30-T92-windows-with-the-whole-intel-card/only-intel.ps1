# T92, in the Windows VM: switches off the VM's own pretend card, so the Intel card is the only one, as in a PC.
# "only-intel.ps1 off" switches it on again. Then it lists the cards DirectX sees.
$card = Get-PnpDevice -Class Display | Where-Object InstanceId -like 'PCI\VEN_1AF4*'
if ($args[0] -eq 'off') { $card | Enable-PnpDevice -Confirm:$false } else { $card | Disable-PnpDevice -Confirm:$false }
Start-Sleep 5
Get-PnpDevice -Class Display, Monitor | Format-Table -AutoSize Class, Status, Problem, FriendlyName
Remove-Item C:\t73\dx.txt -ErrorAction SilentlyContinue
Start-Process dxdiag -ArgumentList '/whql:off /t C:\t73\dx.txt'
for ($i = 0; $i -lt 40 -and -not (Test-Path C:\t73\dx.txt); $i++) { Start-Sleep 1 }
Start-Sleep 1
Select-String -Path C:\t73\dx.txt -Pattern 'Card name', 'Feature Levels', 'Driver Model', 'Current Mode', 'Monitor Name', 'Output Type', 'Device Type', 'Device Problem' |
  ForEach-Object { $_.Line }
