---
date: {{hier}}
type: incident
tags: [incident, atlas]
---
# Incident - failed backup

- Severity: medium
- Status: resolved

## Symptoms

The night backup stopped halfway, without an alert.

## Timeline

- 02:10: start of the backup
- 03:40: stop, destination disk full
- 08:15: noticed when reading the log

## Diagnosis

```bash
df -h /backups
```

The volume was full because of old archives that were never purged.

## Resolution

Purge of the archives older than 90 days, then a new run: full backup, checked.

## Next

This is one of the reasons for [[Project Atlas]].

- [ ] @sacha add an alert when the volume goes over 80% ({{semaine}})
- [x] @me check the backup of the following night
