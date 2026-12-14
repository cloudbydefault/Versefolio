/** Minimal Markdown preview for personal notes (no external deps). */
export function renderMarkdownPreview(src: string): string {
  const escaped = src
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
  let html = escaped
    .replace(/^### (.+)$/gm, "<h3>$1</h3>")
    .replace(/^## (.+)$/gm, "<h2>$1</h2>")
    .replace(/^# (.+)$/gm, "<h1>$1</h1>")
    .replace(/\*\*(.+?)\*\*/g, "<strong>$1</strong>")
    .replace(/\*(.+?)\*/g, "<em>$1</em>")
    .replace(/^> (.+)$/gm, "<blockquote>$1</blockquote>")
    .replace(/^- \[ \] (.+)$/gm, '<div class="vf-md-check"><input type="checkbox" disabled /> $1</div>')
    .replace(/^- \[x\] (.+)$/gim, '<div class="vf-md-check"><input type="checkbox" checked disabled /> $1</div>')
    .replace(/^- (.+)$/gm, "<li>$1</li>")
    .replace(
      /\[([^\]]+)\]\((vf:[^)]+)\)/g,
      '<a href="#" class="vf-research-link" data-vf-uri="$2">$1</a>',
    );
  html = html.replace(/(<li>.*<\/li>\n?)+/g, (m) => `<ul>${m}</ul>`);
  html = html.replace(/\n{2,}/g, "</p><p>");
  return `<div class="vf-md-preview"><p>${html}</p></div>`;
}