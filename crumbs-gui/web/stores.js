// Append a store to the sidebar's saved list unless it is already there.
// No cap and no sort: entries leave only when the user removes them, and
// renderSidebar owns the display order.
export function withRecentStore(stores, path) {
  return stores.includes(path) ? stores : [...stores, path];
}
