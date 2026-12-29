export const rulesTool = 'arch_rules';

export const checkTool = 'arch_check';

export const showDependencies = 'Show dependencies';

export const toolGroups = {
  code: 'Code',
  arch: 'Architecture',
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
    arch_overview: 'View structure',
    arch_dependencies: 'Dependencies',
    [rulesTool]: 'Inspect rules',
    [checkTool]: 'Run checks',
    docs_search: 'Search documents',
    docs_read: 'Read document',
    docs_save: 'Save document',
    docs_append: 'Append text',
    docs_templates_read: 'Browse templates',
    docs_templates_create: 'Create template',
    annotations_search: 'Search annotations',
    annotations_read: 'Read annotations',
    annotations_save: 'Write annotation',
    annotations_delete: 'Delete annotation',
    annotations_create: 'Add annotation',
    annotations_update: 'Update annotation',
    catalog_delete: 'Delete definition',
    ui_start: 'Open project UI',
    workflow_start: 'Start run',
    workflow_status: 'Run status',
    workflow_mark: 'Update progress',
    workflow_apply: 'Apply spec',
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
