# Blocs de code

Un bloc de code commence et finit par une ligne de trois accents graves. Le nom du langage, après les accents du début, active la coloration. Le bouton « Copier » apparaît au survol de la première ligne.

```sql
SELECT name, state_desc, recovery_model_desc
FROM sys.databases
WHERE database_id > 4
ORDER BY name;
```

```bash
# Espace libre par volume
df -h | sort -k5 -r | head -5
```

```powershell
Get-Service | Where-Object Status -eq 'Running' | Select-Object -First 5
```

```json
{ "environnement": "recette", "replicas": 2 }
```

Langages reconnus : SQL (T-SQL par défaut, `postgres`, `mysql`, `plsql`), PowerShell, Bash, Python, JSON, YAML, TOML, Dockerfile et diff.

Pour un mot de code dans une phrase, un seul accent grave de chaque côté suffit, ou Cmd+E : `sys.databases`.

## À essayer

- [ ] Copier une des commandes avec le bouton « Copier »
- [ ] Écrire un bloc `python` de deux lignes
- [ ] Sélectionner un mot et faire Cmd+E

Suite : [[Diagrammes]].
