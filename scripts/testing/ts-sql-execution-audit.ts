import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";

export const repositoryRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const sql = /\b(?:SELECT|INSERT\s+INTO|UPDATE\s+\w+\s+SET|DELETE\s+FROM|TRUNCATE|LOCK\s+TABLE|FOR\s+UPDATE|FOR\s+SHARE|pg_advisory_xact_lock|BEGIN|COMMIT|ROLLBACK|SAVEPOINT|RELEASE\s+SAVEPOINT|SET\s+(?:LOCAL\s+)?)\b/i;
type Import = { specifier: string; imported: string };
type Source = {
  path: string;
  text: string;
  tree: ts.SourceFile;
  exports: Set<string>;
  exportNodes: Map<string, ts.Node>;
  imports: Map<string, Import>;
  reexports: Map<string, Import>;
  starReexports: string[];
  jsonImports: Set<string>;
};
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
        const exportNodes = new Map<string, ts.Node>();
        const imports = new Map<string, Import>();
        const reexports = new Map<string, Import>();
        const starReexports: string[] = [];
        const jsonImports = new Set<string>();
        for (const statement of tree.statements) {
          if (ts.isImportDeclaration(statement) && ts.isStringLiteral(statement.moduleSpecifier)) {
            const specifier = statement.moduleSpecifier.text;
            const clause = statement.importClause;
            const names: Array<[string, string]> = [];
            if (clause?.name) names.push([clause.name.text, "default"]);
            const named = clause?.namedBindings;
            if (named && ts.isNamespaceImport(named)) names.push([named.name.text, "*"]);
            if (named && ts.isNamedImports(named)) {
              for (const element of named.elements) names.push([element.name.text, element.propertyName?.text ?? element.name.text]);
            }
            if (specifier.endsWith(".json")) {
              const file = resolve(dirname(full), specifier);
              if (existsSync(file) && sql.test(readFileSync(file, "utf8"))) for (const [local] of names) jsonImports.add(local);
            }
            if (specifier.startsWith(".")) for (const [local, imported] of names) imports.set(local, { specifier, imported });
          }
          if (ts.isExportDeclaration(statement)) {
            if (!statement.exportClause) continue;
            if (ts.isNamespaceExport(statement.exportClause)) {
              if (statement.moduleSpecifier && ts.isStringLiteral(statement.moduleSpecifier)) starReexports.push(statement.moduleSpecifier.text);
              continue;
            }
            if (!ts.isNamedExports(statement.exportClause)) continue;
            for (const element of statement.exportClause.elements) {
              const name = element.name.text;
              exports.add(name);
              exportNodes.set(name, statement);
              if (statement.moduleSpecifier && ts.isStringLiteral(statement.moduleSpecifier)) {
                reexports.set(name, { specifier: statement.moduleSpecifier.text, imported: element.propertyName?.text ?? name });
              }
            }
          }
          if (ts.canHaveModifiers(statement) && ts.getModifiers(statement)?.some(modifier => modifier.kind === ts.SyntaxKind.ExportKeyword)) {
            if ((ts.isFunctionDeclaration(statement) || ts.isClassDeclaration(statement)) && statement.name) {
              exports.add(statement.name.text);
              exportNodes.set(statement.name.text, statement);
            }
            if (ts.isVariableStatement(statement)) {
              for (const declaration of statement.declarationList.declarations) {
                if (ts.isIdentifier(declaration.name)) {
                  exports.add(declaration.name.text);
                  exportNodes.set(declaration.name.text, declaration);
                }
              }
            }
          }
        }
        rows.push({ path, text, tree, exports, exportNodes, imports, reexports, starReexports, jsonImports });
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

function mentions(text: string, names: Set<string>): boolean {
  for (const name of names) if (new RegExp(`\\b${name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}\\b`).test(text)) return true;
  return false;
}

export function audit(root = repositoryRoot): Finding[] {
  const rows = sources(root);
  const byPath = new Map(rows.map(row => [row.path, row]));
  const taintedExports = new Map(rows.map(row => [row.path, new Set<string>()]));
  const taintedLocals = new Map(rows.map(row => [row.path, new Set(row.jsonImports)]));
  let changed = true;
  while (changed) {
    changed = false;
    for (const row of rows) {
      const locals = taintedLocals.get(row.path)!;
      const exported = taintedExports.get(row.path)!;
      for (const [local, imported] of row.imports) {
        const target = resolveModule(root, row.path, imported.specifier);
        const source = target ? taintedExports.get(target) : undefined;
        if (source && (imported.imported === "*" ? source.size : source.has(imported.imported)) && !locals.has(local)) {
          locals.add(local);
          changed = true;
        }
      }
      for (const [name, imported] of row.reexports) {
        const target = resolveModule(root, row.path, imported.specifier);
        if (target && taintedExports.get(target)?.has(imported.imported) && !exported.has(name)) {
          exported.add(name);
          changed = true;
        }
      }
      for (const specifier of row.starReexports) {
        const target = resolveModule(root, row.path, specifier);
        for (const name of target ? taintedExports.get(target) ?? [] : []) {
          if (!exported.has(name)) { exported.add(name); changed = true; }
        }
      }
      for (const [name, node] of row.exportNodes) {
        if (!exported.has(name) && mentions(node.getText(row.tree), locals)) {
          exported.add(name);
          changed = true;
        }
      }
      const visit = (node: ts.Node): void => {
        if (ts.isVariableDeclaration(node) && ts.isIdentifier(node.name) && node.initializer) {
          const text = node.initializer.getText(row.tree);
          if (!locals.has(node.name.text) && (sql.test(text) || mentions(text, locals))) {
            locals.add(node.name.text);
            changed = true;
          }
        }
        if ((ts.isFunctionDeclaration(node) || ts.isFunctionExpression(node)) && node.name && !locals.has(node.name.text)) {
          const text = node.getText(row.tree);
          if (sql.test(text) || mentions(text, locals)) { locals.add(node.name.text); changed = true; }
        }
        ts.forEachChild(node, visit);
      };
      visit(row.tree);
    }
  }
  const findings: Finding[] = [];
  for (const row of rows) {
    const localTainted = taintedLocals.get(row.path)!;
    const visit = (node: ts.Node): void => {
      if (ts.isCallExpression(node)) {
        const expression = node.expression;
        const prepare = ts.isPropertyAccessExpression(expression) && ["prepare", "query", "execute"].includes(expression.name.text);
        const assertion = ts.isIdentifier(expression) && expression.text === "assertion";
        if (prepare || assertion) {
          const argument = node.arguments[assertion ? 3 : 0];
          if (argument) {
            const text = argument.getText(row.tree);
            const rendered = mentions(text, localTainted);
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
