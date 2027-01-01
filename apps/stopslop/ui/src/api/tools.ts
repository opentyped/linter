export const rulesTool = 'arch_rules';

export const checkTool = 'arch_check';

export const showDependencies = 'Show dependencies';

export const resourceOrigins = {
  builtin: 'Built-in',
  override: 'Project override',
  project: 'Project',
};

const builtin = resourceOrigins.builtin.toLowerCase();

export const resetToBuiltin = `Reset to ${builtin}`;

export const templateActions = {
  create: 'Create template',
  edit: 'Edit template',
  compare: `Compare with ${builtin}`,
  delete: 'Delete template',
};

export const completedStages = 'Completed stages';

export const allAcceptedStages = 'All accepted stages';

export const workflowTools = {
  status: 'workflow_status',
  brief: 'workflow_brief',
  claim: 'workflow_claim',
  submit: 'workflow_submit',
  consolidate: 'workflow_consolidate',
  diff: 'workflow_diff',
  output: 'workflow_output',
} as const;

export function resolveConflicts(paths: string[]) {
  return `Resolve conflicts in ${paths.join(', ')}`;
}

export const toolGroups = {
  code: 'Code',
  arch: 'Architecture',
  knowledge: 'Knowledge graph',
  ontology: 'Ontology',
  flows: 'Flow',
  docs: 'Documents',
  annotations: 'Annotations',
  workflow: 'Workflows',
  catalog: 'Catalog',
};

const labels = new Map(
  Object.entries({
    code_search: 'Search code',
    code_outline: 'Browse outline',
    code_expand: 'Read source',
    code_impact: 'Find usages',
    knowledge_graphs: 'List graphs',
    ontology_read: 'Inspect ontologies',
    ontology_save: 'Define an ontology',
    knowledge_notes: 'Read design notes',
    knowledge_manage: 'Manage graphs',
    knowledge_note: 'Comment on a node',
    knowledge_read: 'Explore graph',
    knowledge_senses: 'Find meanings',
    knowledge_save: 'Edit relationships',
    knowledge_link: 'Link to code',
    knowledge_evaluate: 'Check policy',
    flows_read: 'Inspect flows',
    flows_save: 'Edit flow',
    flows_run: 'Simulate flow',
    arch_overview: 'View structure',
    arch_dependencies: 'Dependencies',
    [rulesTool]: 'Inspect rules',
    [checkTool]: 'Run checks',
    docs_search: 'Search documents',
    docs_read: 'Read document',
    docs_save: 'Save document',
    docs_append: 'Append text',
    docs_templates_read: 'Browse templates',
    docs_templates_create: templateActions.create,
    docs_templates_edit: templateActions.edit,
    docs_templates_delete: 'Reset or delete template',
    annotations_search: 'Search annotations',
    annotations_read: 'Read annotations',
    annotations_save: 'Write annotation',
    annotations_delete: 'Delete annotation',
    annotations_create: 'Add annotation',
    annotations_update: 'Update annotation',
    catalog_delete: 'Delete definition',
    ui_start: 'Open project UI',
    [workflowTools.status]: 'Run status',
    [workflowTools.brief]: 'View assignment',
    [workflowTools.claim]: 'Claim assignment',
    [workflowTools.submit]: 'Submit evidence',
    [workflowTools.consolidate]: 'Consolidate stage',
    [workflowTools.diff]: 'Review changes',
    [workflowTools.output]: 'Read output',
    catalog_search: 'Search catalog',
    catalog_read: 'View definitions',
    catalog_save: 'Save definition',
  }),
);

export function toolLabel(name: string) {
  return labels.get(name) ?? name.replaceAll('_', ' ');
}

export function toolGroup(name: string) {
  return Object.entries(toolGroups).find(([key]) => name.startsWith(key + '_'))?.[1] ?? 'Other';
}
