import type { Contact } from "./contactBook";

function cells(source: string): string[][] {
  const rows: string[][] = [];
  let row: string[] = [], cell = "", quoted = false;
  for (let i = 0; i < source.length; i++) {
    const c = source[i];
    if (c === '"') {
      if (quoted && source[i + 1] === '"') { cell += '"'; i++; }
      else quoted = !quoted;
    } else if (!quoted && (c === "," || c === "\t" || c === "\n")) {
      row.push(cell.trim());
      cell = "";
      if (c === "\n") { rows.push(row); row = []; }
    } else cell += c;
  }
  if (quoted) throw new Error("contactImportInvalid");
  row.push(cell.trim());
  rows.push(row);
  return rows.filter(fields => fields.some(Boolean));
}

const address = /^[^\s@<>,;]+@[^\s@<>,;]+\.[^\s@<>,;]+$/;
export function parseContacts(source: string, groupId: string): Contact[] {
  const rows = cells(source.replace(/^\uFEFF/, "").replace(/\r\n?/g, "\n"));
  const header = rows[0]?.map(field => field.toLowerCase()) ?? [];
  const emailColumn = header.findIndex(field => ["email", "email address", "e-mail address", "e-mail 1 - value", "이메일", "이메일 주소"].includes(field));
  const nameColumn = header.findIndex(field => ["name", "display name", "이름"].includes(field));
  const descriptionColumn = header.findIndex(field => ["description", "notes", "설명"].includes(field));
  if (emailColumn >= 0) rows.shift();
  const contacts: Contact[] = [];
  function add(email: string, name = "", description = "") {
    if (!address.test(email)) throw new Error("contactImportInvalid");
    contacts.push({ email, name: name || email, description, groupId });
  }
  for (const row of rows) {
    if (emailColumn >= 0) add(row[emailColumn] ?? "", row[nameColumn], row[descriptionColumn]);
    else if (row.every(field => address.test(field))) row.forEach(email => add(email));
    else if (row.length === 1) {
      const match = row[0].match(/^(.*?)\s*<([^<>]+)>$/);
      if (!match) throw new Error("contactImportInvalid");
      add(match[2], match[1]);
    } else {
      const firstIsEmail = address.test(row[0]);
      if (row.length > 3) throw new Error("contactImportInvalid");
      add(row[firstIsEmail ? 0 : 1], row[firstIsEmail ? 1 : 0], row[2]);
    }
  }
  if (!contacts.length) throw new Error("contactImportInvalid");
  return contacts;
}
