/**
 * Gives each cell of a table the title of its column, as `data-title`. On a phone, where a table is
 * too wide, a row becomes a block, and each of its cells needs that title: see `.guide td` in the styles.
 */
export const cellTitles = {
  name: 'cell-titles',
  element: {
    filter: ['table'],
    visit(table, ctx) {
      const cells = (node, name) => node.children.flatMap((child) => (child.tagName === name ? [child] : child.children ? cells(child, name) : []));
      const titles = cells(table, 'th').map((title) => ctx.textContent(title));
      for (const row of cells(table, 'tr')) {
        cells(row, 'td').forEach((cell, i) => ctx.setProperty(cell, 'dataTitle', titles[i]));
      }
    },
  },
};
