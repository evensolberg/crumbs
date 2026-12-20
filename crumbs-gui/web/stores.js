// The sidebar's saved store list. It is curated by hand (add/remove buttons),
// so it is uncapped: a cap applied after the alphabetical sort silently
// dropped any new store that sorted last once 20 were saved (cr-6ju).
export function withRecentStore(stores, path) {
  if (stores.includes(path)) return [...stores];
  return [...stores, path].sort((a, b) => a.toLowerCase().localeCompare(b.toLowerCase()));
}
