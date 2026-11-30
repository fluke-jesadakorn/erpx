import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";

export const repositoryRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const sql = /\b(?:SELECT|INSERT\s+INTO|UPDATE\s+\w+\s+SET|DELETE\s+FROM|LOCK\s+TABLE|FOR\s+UPDATE|FOR\s+SHARE|pg_advisory_xact_lock)\b/i;
type Source = { path: string; text: string; tree: ts.SourceFile; exports: Set<string>; imports: Map<string, string>; jsonSql: boolean };
type Finding = { path: string; line: number; kind: "json-renderer" | "literal"; snippet: string };

function sources(root: string): Source[] {
  const rows: Source[] = [];
  const visit = (dir: string) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const full = join(dir, entry.name);
      if (entry.isDirectory()) visit(full);
      else if (entry.isFile() && entry.name.endsWith(".ts") && !/\.(?:test|spec)\.ts$/.test(entry.name)) {
        const path = relative(root, full).replaceAll("\\", "/");
        if (!/^modules\/[^/]+\/server\/src\//.test(path)) continue;
        const text = readFileSync(full, "utf8");
        const tree = ts.createSourceFile(path, text, ts.ScriptTarget.Latest, true);
        const exports = new Set<string>();
        const imports = new Map<string, string>();
        let jsonSql = false;
        for (const statement of tree.statements) {
          if (ts.isImportDeclaration(statement) && ts.isStringLiteral(statement.moduleSpecifier)) {
            const specifier = statement.moduleSpecifier.text;
            if (specifier.endsWith(".json")) {
              const file = resolve(dirname(full), specifier);
              if (existsSync(file) && sql.test(readFileSync(file, "utf8"))) jsonSql = true;
            }
            if (specifier.startsWith(".")) {
              const clause = statement.importClause;
              if (clause?.name) imports.set(clause.name.text, specifier);
              const named = clause?.namedBindings;
              if (named && ts.isNamedImports(named)) for (const element of named.elements) imports.set(element.name.text, specifier);
              if (named && ts.isNamespaceImport(named)) imports.set(named.name.text, specifier);
            }
          }
          if (ts.isExportDeclaration(statement) && statement.exportClause && ts.isNamedExports(statement.exportClause)) {
            for (const element of statement.exportClause.elements) exports.add(element.name.text);
          }
          if (ts.canHaveModifiers(statement) && ts.getModifiers(statement)?.some(modifier => modifier.kind === ts.SyntaxKind.ExportKeyword)) {
            if ((ts.isFunctionDeclaration(statement) || ts.isClassDeclaration(statement)) && statement.name) exports.add(statement.name.text);
            if (ts.isVariableStatement(statement)) for (const declaration of statement.declarationList.declarations) if (ts.isIdentifier(declaration.name)) exports.add(declaration.name.text);
          }
        }
        rows.push({ path, text, tree, exports, imports, jsonSql });
      }
    }
  };
  visit(join(root, "modules"));
  return rows;
}

function resolveModule(root: string, from: string, specifier: string): string | undefined {
  const base = resolve(dirname(join(root, from)), specifier);
  for (const candidate of [base, `${base}.ts`, join(base, "index.ts")]) {
    const path = relative(root, candidate).replaceAll("\\", "/");
    if (existsSync(candidate) && candidate.endsWith(".ts")) return path;
  }
  return undefined;
}

export function audit(root = repositoryRoot): Finding[] {
  const rows = sources(root);
  const byPath = new Map(rows.map(row => [row.path, row]));
  const renderers = new Set(rows.filter(row => row.jsonSql).map(row => row.path));
  const tainted = new Map<string, Set<string>>();
  for (const row of rows) if (renderers.has(row.path)) tainted.set(row.path, new Set(row.exports));
  let changed = true;
  while (changed) {
    changed = false;
    for (const row of rows) {
      if (tainted.has(row.path)) continue;
      const names = new Set<string>();
      for (const [local, specifier] of row.imports) {
        const target = resolveModule(root, row.path, specifier);
        const imported = tainted.get(target ?? "");
        if (!imported) continue;
        names.add(local);
      }
      if (names.size) { tainted.set(row.path, names); changed = true; }
    }
  }
  const findings: Finding[] = [];
  for (const row of rows) {
    const localTainted = tainted.get(row.path) ?? new Set<string>();
    const visit = (node: ts.Node): void => {
      if (ts.isCallExpression(node)) {
        const expression = node.expression;
        const prepare = ts.isPropertyAccessExpression(expression) && expression.name.text === "prepare";
        const assertion = ts.isIdentifier(expression) && expression.text === "assertion";
        if (prepare || assertion) {
          const argument = node.arguments[0];
          if (argument) {
            const text = argument.getText(row.tree);
            const rendered = [...localTainted].some(name => new RegExp(`\\b${name}\\b`).test(text));
            if (rendered || sql.test(text)) {
              const line = row.tree.getLineAndCharacterOfPosition(node.getStart(row.tree)).line + 1;
              findings.push({ path: row.path, line, kind: rendered ? "json-renderer" : "literal", snippet: text.slice(0, 160) });
            }
          }
        }
      }
      ts.forEachChild(node, visit);
    };
    visit(row.tree);
  }
  return findings.sort((left, right) => left.path.localeCompare(right.path) || left.line - right.line);
}

if (import.meta.main) {
  const findings = audit();
  for (const finding of findings) console.log(`${finding.path}:${finding.line}:${finding.kind}:${finding.snippet}`);
  console.log(`TS_SQL_EXECUTION_AUDIT:${findings.length} (static call-site inventory; reachability requires entrypoint analysis)`);
  if (process.argv.includes("--check") && findings.length) process.exitCode = 1;
}
