import { join } from 'node:path';
import * as vs from 'vscode';

import { titlePrefix, type Finding } from './model';
import type { Project } from './project';

function diagnostic(finding: Finding) {
  const line = Math.max(0, (finding.line ?? 1) - 1);
  const range = new vs.Range(line, 0, line, Number.MAX_SAFE_INTEGER);
  const message = [finding.message, finding.hint].filter(Boolean).join('\n');
  const severity = finding.firm ? vs.DiagnosticSeverity.Error : vs.DiagnosticSeverity.Warning;
  const issue = new vs.Diagnostic(range, message, severity);
  issue.source = 'Stopslop';
  issue.code = finding.rule;
  return issue;
}

export class Checks {
  private readonly diagnostics = vs.languages.createDiagnosticCollection('stopslop');
  private readonly byProject = new Map<Project, vs.Uri[]>();
  private readonly latest = new Map<Project, symbol>();

  async run(project: Project, manual: boolean) {
    const token = Symbol();
    this.latest.set(project, token);
    try {
      const { findings, unasked } = await project.cli.check();
      if (token !== this.latest.get(project)) return;
      this.publish(project, findings);
      if (manual) {
        const skipped = unasked.length ? ' · Skipped ' + unasked.join(', ') : '';
        const status = findings.length + (findings.length === 1 ? ' finding' : ' findings');
        vs.window.setStatusBarMessage(titlePrefix + status + skipped, 6000);
        if (findings.length) await vs.commands.executeCommand('workbench.actions.view.problems');
      }
    } catch (error) {
      if (token !== this.latest.get(project)) return;
      this.publish(project, []);
      throw error;
    }
  }

  private publish(project: Project, findings: Finding[]) {
    const grouped = new Map<string, vs.Diagnostic[]>();
    for (const finding of findings) {
      const path = join(project.root, finding.path);
      const issues = grouped.get(path) ?? [];
      issues.push(diagnostic(finding));
      grouped.set(path, issues);
    }
    for (const uri of this.byProject.get(project) ?? []) this.diagnostics.delete(uri);
    const entries: [vs.Uri, vs.Diagnostic[]][] = Array.from(grouped, ([path, issues]) => [
      vs.Uri.file(path),
      issues,
    ]);
    this.diagnostics.set(entries);
    this.byProject.set(
      project,
      entries.map(([uri]) => uri),
    );
  }

  reset() {
    this.byProject.clear();
    this.latest.clear();
    this.diagnostics.clear();
  }

  dispose() {
    this.reset();
    this.diagnostics.dispose();
  }
}
