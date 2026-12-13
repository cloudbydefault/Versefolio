const NT_BOOKS = new Set([
  "Matt", "Mark", "Luke", "John", "Acts", "Rom", "1Cor", "2Cor", "Gal", "Eph", "Phil", "Col",
  "1Thess", "2Thess", "1Tim", "2Tim", "Titus", "Phlm", "Heb", "Jas", "1Pet", "2Pet", "1John",
  "2John", "3John", "Jude", "Rev",
]);

export function olEditionForBook(osisId: string): string | null {
  if (NT_BOOKS.has(osisId)) return "SBLGNT";
  return "TAHOT";
}

export function isStrongQuery(query: string): boolean {
  return /^[HG]\d{1,5}([ab])?$/i.test(query.trim());
}