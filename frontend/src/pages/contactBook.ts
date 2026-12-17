export const recipientContacts = Symbol("recipientContacts");
export const contactIcons = ["contacts", "accounts", "mailbox", "tag", "domains", "security", "compose", "settings",
  "home", "briefcase", "star", "heart", "calendar", "book", "music", "camera"] as const;
export type ContactIcon = typeof contactIcons[number];
export type Contact = { id?: number; icon?: ContactIcon; email: string; name: string; description: string; kind?: "group"; groupId?: string };

export async function contactBook(scope: string, contact?: Contact): Promise<Contact[]> {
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
      if (contact?.id !== undefined) {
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
