let db;
function open() {
  return db ??= new Promise((ok, fail) => {
    const r = indexedDB.open('unstuck-rust', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('kv');
    r.onsuccess = () => ok(r.result);
    r.onerror = () => fail(r.error);
  });
}
async function run(mode, act) {
  const tx = (await open()).transaction('kv', mode);
  const req = act(tx.objectStore('kv'));
  return new Promise((ok, fail) => {
    tx.oncomplete = () => ok(req.result);
    tx.onabort = tx.onerror = () => fail(tx.error);
  });
}
export const get = key => run('readonly', s => s.get(key));
export const put = (key, value) => run('readwrite', s => s.put(value, key));
