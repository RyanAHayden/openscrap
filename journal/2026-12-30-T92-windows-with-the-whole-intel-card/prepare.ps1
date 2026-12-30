# T92, in the Windows VM: unpacks openscrap and the scrapbook into C:\t73 and adds the Intel driver.
# Beside it in C:\t73: openscrap.zip, books.tgz and intel.cab.
$ProgressPreference = 'SilentlyContinue'
Set-Location C:\t73
tar -xf openscrap.zip
tar -xf books.tgz
# The zip may hold one folder: the watch script wants openscrap.exe in C:\t73 itself.
$exe = Get-ChildItem -Recurse -Filter openscrap.exe | Select-Object -First 1
if ($exe.DirectoryName -ne 'C:\t73') { Copy-Item "$($exe.DirectoryName)\*" C:\t73 -Recurse -Force }
New-Item -ItemType Directory -Force C:\driver | Out-Null
expand.exe -F:* C:\t73\intel.cab C:\driver | Select-Object -Last 2
Get-ChildItem C:\driver -Recurse -Filter *.inf | ForEach-Object { pnputil /add-driver $_.FullName /install | Select-Object -Last 3 }
Get-ChildItem C:\t73 | Select-Object Length, Name | Format-Table -AutoSize
