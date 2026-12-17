import type {RecordRow} from "./setupGuide";

type ExportRow = RecordRow & {status?: string};

// BIND TXT strings hold at most 255 octets. Adjacent strings form one record.
function quoteTxt(value: string): string {
  const bytes = new TextEncoder().encode(value);
  const chunks: string[] = [];
  for (let start = 0; start < bytes.length; start += 255) {
    const text = Array.from(bytes.subarray(start, start + 255), byte => {
      const char = String.fromCharCode(byte);
      if (char === '"' || char === "\\") return "\\" + char;
      return byte < 32 || byte > 126 ? "\\" + String(byte).padStart(3, "0") : char;
    }).join("");
    chunks.push('"' + text + '"');
  }
  return chunks.join(" ");
}

export function sectionZone(domain: string, rows: ExportRow[], ttl = 3600): string {
  const origin = domain.toLowerCase().replace(/\.$/, "");
  const lines: string[] = [];
  for (const row of rows) {
    const host = row.fqdn.toLowerCase().replace(/\.$/, "");
    if (!row.value || row.status === "duplicate" || !/^[\w.-]+$/.test(host)
      || (host !== origin && !host.endsWith("." + origin))) continue;
    let data: string;
    if (row.kind === "TXT") data = quoteTxt(row.value);
    else if (row.kind === "MX" && row.priority != null && /^[\w.-]+$/.test(row.value)) {
      data = row.priority + " " + row.value.replace(/\.$/, "") + ".";
    } else continue;
    lines.push(host + ". " + ttl + " IN " + row.kind + " " + data);
  }
  return lines.length ? ["$ORIGIN " + origin + ".", ...lines, ""].join("\n") : "";
}
