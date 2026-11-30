# Safety rules

The app must never silently:
- format a disk or partition,
- resize, move, delete, or create partitions,
- convert MBR to GPT or GPT to MBR,
- overwrite EFI boot files,
- modify Windows BCD or GRUB,
- change Secure Boot or firmware settings.

All future write operations require a clear plan preview, exact target identification, user confirmation, backup, rollback path, and audit log. The current build has no disk-writing functionality.