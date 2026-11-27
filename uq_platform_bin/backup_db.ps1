# Backup SQLite via VACUUM INTO — jamais de copie brute (WAL).
$src = "uq_platform.db"
$dst = "uq_backup_$(Get-Date -Format 'yyyy-MM-dd').db"
sqlite3 $src "VACUUM INTO '$dst';"
Get-ChildItem uq_backup_*.db | Sort-Object LastWriteTime -Descending | Select-Object -Skip 7 | Remove-Item -Force
Write-Host "Backup: $dst"
