export function formatTokens(n: number): string {
  if (!Number.isFinite(n)) return '0';
  const sign = n < 0 ? '-' : '';
  const abs = Math.abs(n);
  if (abs >= 1e9) return sign + (abs / 1e9).toFixed(2) + 'B';
  if (abs >= 1e6) return sign + (abs / 1e6).toFixed(2) + 'M';
  if (abs >= 1e3) return sign + (abs / 1e3).toFixed(1) + 'K';
  return sign + Math.round(abs).toLocaleString();
}

export function formatCurrency(n: number): string {
  if (!Number.isFinite(n)) return '$0.00';
  const sign = n < 0 ? '-' : '';
  const abs = Math.abs(n);
  if (abs > 0 && abs < 0.01) return sign + '$' + abs.toFixed(4);
  return sign + '$' + abs.toFixed(2);
}

export function formatRelativeTime(isoStr: string): string {
  if (!isoStr) return 'Unknown';
  const date = new Date(isoStr);
  const diffMs = Date.now() - date.getTime();
  if (Number.isNaN(diffMs) || diffMs < 0) return 'Just now';
  const mins = Math.floor(diffMs / 60000);
  if (mins < 1) return 'Just now';
  if (mins < 60) return `${mins}m ago`;
  const hours = Math.floor(mins / 60);
  if (hours < 24) return `${hours}h ago`;
  const days = Math.floor(hours / 24);
  return `${days}d ago`;
}

export function inferProvider(modelName: string): string {
  const lower = modelName.toLowerCase();
  if (lower.includes('claude')) return 'Anthropic';
  if (lower.includes('gemini')) return 'Google';
  if (lower.includes('gpt') || lower.includes('codex') || lower.includes('o1') || lower.includes('o3') || lower.includes('o4')) {
    return 'OpenAI';
  }
  if (lower.includes('deepseek')) return 'DeepSeek';
  if (lower.includes('grok')) return 'xAI';
  return 'Other';
}

let activeModelCatalog: Record<string, string> = {};

export function setModelCatalog(labels?: Record<string, string>): void {
  activeModelCatalog = labels ?? {};
}

const EFFORT_SUFFIX_RE = /-(tiered|high|medium|low|thinking|trial)$/i;

export function formatModelLabel(rawId: string): string {
  return formatModelLabelWithCatalog(rawId, activeModelCatalog);
}

export function formatModelLabelWithCatalog(rawId: string, catalog: Record<string, string>): string {
  if (!rawId) return 'Unknown';
  const rawLower = rawId.toLowerCase();
  const baseRaw = rawId.split('/').pop() ?? rawId;
  const baseLower = baseRaw.toLowerCase();

  // Direct exact match in catalog (before stripping effort)
  if (catalog[rawLower]) return catalog[rawLower];
  if (catalog[baseLower]) return catalog[baseLower];

  // Strip trailing YYYY-MM-DD date suffix (e.g., gpt-4.1-2025-04-14)
  let withoutDate = baseRaw.replace(/-\d{4}-\d{2}-\d{2}$/, '');

  // Extract trailing thinking effort / tier tokens (e.g., -tiered-high, -high, -thinking)
  const efforts: string[] = [];
  while (true) {
    const m = withoutDate.match(EFFORT_SUFFIX_RE);
    if (!m) break;
    efforts.unshift(m[1].charAt(0).toUpperCase() + m[1].slice(1).toLowerCase());
    withoutDate = withoutDate.slice(0, withoutDate.length - m[0].length);
  }

  const effortSuffix = efforts.length > 0 ? ` (${efforts.join(' ')})` : '';
  const strippedLower = withoutDate.toLowerCase();

  // Base model lookup in models.dev catalog
  if (catalog[strippedLower]) {
    return `${catalog[strippedLower]}${effortSuffix}`;
  }

  const parts = withoutDate.split('-').filter(Boolean);
  if (parts.length === 0) return rawId;

  // Merge consecutive single-digit version tokens (e.g., ["4", "6"] -> ["4.6"])
  const merged: string[] = [];
  for (let i = 0; i < parts.length; i++) {
    const cur = parts[i];
    const next = parts[i + 1];
    if (/^\d$/.test(cur) && next && /^\d$/.test(next)) {
      merged.push(`${cur}.${next}`);
      i++;
    } else {
      merged.push(cur);
    }
  }

  const brandMap: Record<string, string> = {
    gpt: 'GPT',
    claude: 'Claude',
    gemini: 'Gemini',
    deepseek: 'DeepSeek',
    grok: 'Grok',
    copilot: 'Copilot',
    mini: 'mini',
    agy: 'AGY',
  };

  let baseFormatted: string;
  if (merged[0].toLowerCase() === 'gpt' && merged.length >= 2) {
    const rest = merged.slice(2).map((t) => brandMap[t.toLowerCase()] ?? t.charAt(0).toUpperCase() + t.slice(1));
    baseFormatted = [`GPT-${merged[1]}`, ...rest].join(' ');
  } else {
    baseFormatted = merged
      .map((t) => {
        const lower = t.toLowerCase();
        if (brandMap[lower]) return brandMap[lower];
        if (/^v\d+(\.\d+)?$/i.test(t)) return t.toUpperCase();
        if (/^\d/.test(t)) return t;
        return t.charAt(0).toUpperCase() + t.slice(1);
      })
      .join(' ');
  }

  return `${baseFormatted}${effortSuffix}`;
}

export function downloadFile(filename: string, content: string, mimeType: string): void {
  const blob = new Blob([content], { type: mimeType });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
}

export function escapeCsvCell(value: unknown): string {
  const str = String(value ?? '');
  if (/[",\n\r]/.test(str)) {
    return `"${str.replace(/"/g, '""')}"`;
  }
  return str;
}
