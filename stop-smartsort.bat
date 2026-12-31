@echo off
powershell -NoProfile -Command "Stop-Process -Name 'smart-sort' -Force -ErrorAction SilentlyContinue"
echo SmartSort stopped (if it was running).
pause
