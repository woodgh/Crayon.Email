export const contactScopeKey = Symbol("contactScope");
export const contactIcons = ["contacts", "accounts", "mailbox", "tag", "domains", "security", "compose", "settings",
  "home", "briefcase", "star", "heart", "calendar", "book", "music", "camera"] as const;
export type ContactIcon = typeof contactIcons[number];
export type Contact = { id?: number; icon?: ContactIcon; email: string; name: string; description: string; kind?: "group"; groupId?: string };

export async function contactBook(scope: string, contact?: Contact | Contact[]): Promise<Contact[]> {
  const db = await new Promise<IDBDatabase>((resolve, reject) => {
    const request = indexedDB.open("crayon-address-book", 1);
    request.onupgradeneeded = () => {
      request.result.createObjectStore("contacts", { autoIncrement: true }).createIndex("scope", "scope");
    };
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
  try {
    return await new Promise<Contact[]>((resolve, reject) => {
      const transaction = db.transaction("contacts", contact ? "readwrite" : "readonly");
      const store = transaction.objectStore("contacts");
      let result: Contact[] = [];
      function readRows() {
        const index = store.index("scope");
        const keys = index.getAllKeys(scope);
        const rows = index.getAll(scope);
        rows.onsuccess = () => {
          result = rows.result.map((row, i) => ({ ...row, id: Number(keys.result[i]) }));
        };
      }
      if (Array.isArray(contact)) {
        const existing = store.index("scope").getAll(scope);
        existing.onsuccess = () => {
          const key = (row: Contact) => JSON.stringify([row.email.toLowerCase(), row.groupId || ""]);
          const seen = new Set(existing.result.filter(row => row.kind !== "group").map(key));
          for (const row of contact) {
            const id = key(row);
            if (seen.has(id)) continue;
            seen.add(id);
            store.add({ ...row, scope });
          }
          readRows();
        };
      } else if (contact?.id !== undefined) {
        const { id, ...fields } = contact;
        const existing = store.get(id);
        existing.onsuccess = () => {
          if (existing.result?.scope !== scope) { transaction.abort(); return; }
          store.put({ ...fields, scope }, id);
          readRows();
        };
      } else {
        if (contact) store.add({ ...contact, scope });
        readRows();
      }
      transaction.oncomplete = () => resolve(result);
      transaction.onabort = () => reject(transaction.error);
    });
  } finally {
    db.close();
  }
}
