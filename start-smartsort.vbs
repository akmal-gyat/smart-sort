Set WshShell = CreateObject("WScript.Shell")
WshShell.CurrentDirectory = "D:\SmartSort"
WshShell.Run """D:\SmartSort\target\release\smart-sort.exe""", 0, False
