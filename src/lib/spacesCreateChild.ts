/** Mirrors `invoke("spaces_create_child", …)` argument shape for tests and the API client. */
export function spacesCreateChildPayload(
  parentId: string,
  name: string,
  description?: string,
): { parentId: string; name: string; description: string | null } {
  const trimmed = name.trim();
  if (!trimmed) {
    throw new Error("Sub-Space name is required");
  }
  const desc = description?.trim();
  return {
    parentId,
    name: trimmed,
    description: desc ? desc : null,
  };
}