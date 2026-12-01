/** Byte editing for the confirm page, owned by design/TECHNICAL.md section 6. */
export const parseValue = (text: string): number[] | null => {
  const tokens = text.trim().split(/\s+/).filter(Boolean);
  if (!tokens.every(token => /^[0-9a-f]{2}$/i.test(token))) return null;
  return tokens.map(token => Number.parseInt(token, 16));
};
