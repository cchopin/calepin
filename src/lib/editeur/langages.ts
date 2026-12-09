// Coloration des blocs de code : associe l'étiquette d'un bloc à un langage.

import { jsonLanguage } from "@codemirror/lang-json";
import { pythonLanguage } from "@codemirror/lang-python";
import { MSSQL, MySQL, PLSQL, PostgreSQL, sql } from "@codemirror/lang-sql";
import { yamlLanguage } from "@codemirror/lang-yaml";
import { type Language, StreamLanguage } from "@codemirror/language";
import { diff } from "@codemirror/legacy-modes/mode/diff";
import { dockerFile } from "@codemirror/legacy-modes/mode/dockerfile";
import { powerShell } from "@codemirror/legacy-modes/mode/powershell";
import { shell } from "@codemirror/legacy-modes/mode/shell";
import { toml } from "@codemirror/legacy-modes/mode/toml";

const tsql = sql({ dialect: MSSQL }).language;
const postgres = sql({ dialect: PostgreSQL }).language;
const mysql = sql({ dialect: MySQL }).language;
const plsql = sql({ dialect: PLSQL }).language;
const bash = StreamLanguage.define(shell);
const powershell = StreamLanguage.define(powerShell);

const LANGAGES: Record<string, Language> = {
  // « sql » sans précision est coloré comme du T-SQL (SQL Server).
  sql: tsql,
  tsql,
  mssql: tsql,
  postgres,
  postgresql: postgres,
  pgsql: postgres,
  psql: postgres,
  mysql,
  mariadb: mysql,
  plsql,
  oracle: plsql,
  bash,
  sh: bash,
  shell: bash,
  zsh: bash,
  console: bash,
  powershell,
  pwsh: powershell,
  ps1: powershell,
  ps: powershell,
  python: pythonLanguage,
  py: pythonLanguage,
  json: jsonLanguage,
  jsonc: jsonLanguage,
  yaml: yamlLanguage,
  yml: yamlLanguage,
  toml: StreamLanguage.define(toml),
  diff: StreamLanguage.define(diff),
  patch: StreamLanguage.define(diff),
  dockerfile: StreamLanguage.define(dockerFile),
  docker: StreamLanguage.define(dockerFile),
};

/** Langage d'un bloc de code d'après son étiquette (« sql », « PowerShell {1,3} », etc.). */
export function langageDuBloc(etiquette: string): Language | null {
  const nom = etiquette.trim().split(/[\s{,]/)[0].toLowerCase();
  return Object.hasOwn(LANGAGES, nom) ? LANGAGES[nom] : null;
}
