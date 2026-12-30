# T92, in the Windows VM: says how Windows sees its graphics cards, and which crashes it wrote down for openscrap.
Get-CimInstance Win32_VideoController |
  Format-List Name, PNPDeviceID, Status, ConfigManagerErrorCode, DriverVersion, AdapterRAM, CurrentHorizontalResolution, CurrentVerticalResolution
Get-PnpDevice -Class Display, Monitor | Format-Table -AutoSize Class, Status, Problem, FriendlyName, InstanceId
Get-WinEvent -FilterHashtable @{LogName = 'Application'; Id = 1000 } -MaxEvents 6 -ErrorAction SilentlyContinue |
  ForEach-Object { $_.TimeCreated.ToString('T') + ' ' + (($_.Message -split "`n")[0..3] -join ' ') }
if (Test-Path C:\t73\screens.txt) { Get-Content C:\t73\screens.txt }
