export function normalizeDomain(value: string) {
  return value.trim().toLowerCase().replace(/\.$/, "");
}

export function validDomainName(value: string) {
  const name = normalizeDomain(value);
  return name.length <= 253 && name.includes(".") && name.split(".").every(
    label => /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/.test(label)
  );
}
