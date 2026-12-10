# Code blocks

A code block starts and ends with a line of three backticks. The name of the language, after the opening backticks, turns on highlighting. The "Copy" button appears when hovering the first line.

```sql
SELECT name, state_desc, recovery_model_desc
FROM sys.databases
WHERE database_id > 4
ORDER BY name;
```

```bash
# Free space per volume
df -h | sort -k5 -r | head -5
```

```powershell
Get-Service | Where-Object Status -eq 'Running' | Select-Object -First 5
```

```json
{ "environment": "staging", "replicas": 2 }
```

Languages recognised: SQL (T-SQL by default, `postgres`, `mysql`, `plsql`), PowerShell, Bash, Python, JSON, YAML, TOML, Dockerfile and diff.

For a word of code in a sentence, a single backtick on each side is enough, or Cmd+E: `sys.databases`.

## Try it

- [ ] Copy one of the commands with the "Copy" button
- [ ] Write a two-line `python` block
- [ ] Select a word and press Cmd+E

Next: [[Diagrams]].
