import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import { execFile } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const rootDir = path.resolve(__dirname, '..');
const buildDir = path.join(rootDir, 'build');
const ccusageBin = path.join(rootDir, 'src-tauri', 'bin', 'ccusage.exe');

const PORT = 3848;

const mimeTypes = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.svg': 'image/svg+xml',
  '.ico': 'image/x-icon',
  '.woff2': 'font/woff2',
};

function executeCcusage(args) {
  return new Promise((resolve, reject) => {
    execFile(ccusageBin, args, { windowsHide: true }, (err, stdout) => {
      if (err) return reject(err);
      try {
        resolve(JSON.parse(stdout));
      } catch (e) {
        reject(e);
      }
    });
  });
}

const server = http.createServer(async (req, res) => {
  res.setHeader('Access-Control-Allow-Origin', '*');
  res.setHeader('Access-Control-Allow-Methods', 'GET, OPTIONS');
  res.setHeader('Access-Control-Allow-Headers', 'Content-Type');

  if (req.method === 'OPTIONS') {
    res.writeHead(200);
    return res.end();
  }

  const url = new URL(req.url, `http://localhost:${PORT}`);
  const pathname = url.pathname;

  if (pathname === '/api/usage' || pathname === '/api/refresh') {
    try {
      const data = await executeCcusage(['--sections', 'daily,session,monthly', '-j', '-O']);
      const totals = data.totals || {};
      const daily = data.daily || [];
      const session = data.session || [];
      const total_tokens = totals.totalTokens || 0;
      const cache_read_tokens = totals.cacheReadTokens || 0;
      const cache_hit_pct = total_tokens > 0 ? (cache_read_tokens / total_tokens) * 100 : 0;

      const latestDate = daily[daily.length - 1]?.period || '';
      let today_tokens = 0;
      let today_cost = 0;
      const modelMap = new Map();
      const timeline = [];

      for (const d of daily) {
        timeline.push({
          date: d.period,
          tokens: d.totalTokens,
          cost: d.totalCost,
          input: d.inputTokens,
          output: d.outputTokens,
          cache_read: d.cacheReadTokens,
        });
        if (d.period === latestDate) {
          today_tokens += d.totalTokens;
          today_cost += d.totalCost;
        }
        for (const m of d.modelBreakdowns || []) {
          const prev = modelMap.get(m.modelName) || { tokens: 0, cost: 0 };
          prev.tokens += (m.inputTokens || 0) + (m.outputTokens || 0) + (m.cacheReadTokens || 0);
          prev.cost += m.cost || 0;
          modelMap.set(m.modelName, prev);
        }
      }

      const models = Array.from(modelMap.entries()).map(([name, stat]) => {
        let provider = 'Other';
        if (name.includes('claude')) provider = 'Anthropic';
        else if (name.includes('gemini')) provider = 'Google';
        else if (name.includes('deepseek')) provider = 'DeepSeek';
        else if (name.includes('grok')) provider = 'xAI';
        else if (name.includes('gpt') || name.includes('codex')) provider = 'OpenAI';
        return {
          name,
          provider,
          tokens: stat.tokens,
          cost: stat.cost,
          percentage: total_tokens > 0 ? (stat.tokens / total_tokens) * 100 : 0,
        };
      }).sort((a, b) => b.cost - a.cost);

      const maxTokens = Math.max(...timeline.map((t) => t.tokens), 1);
      const grass = timeline.slice(-182).map((t) => {
        let level = 0;
        if (t.tokens > 0) {
          if (t.tokens < maxTokens / 8) level = 1;
          else if (t.tokens < maxTokens / 4) level = 2;
          else if (t.tokens < maxTokens / 2) level = 3;
          else level = 4;
        }
        return { date: t.date, tokens: t.tokens, level };
      });

      const summary = {
        total_tokens,
        input_tokens: totals.inputTokens || 0,
        output_tokens: totals.outputTokens || 0,
        cache_read_tokens,
        cache_creation_tokens: totals.cacheCreationTokens || 0,
        cache_hit_pct,
        total_cost: totals.totalCost || 0,
        today_tokens,
        today_cost,
        active_days: timeline.length,
        sessions: session.length || Math.round(timeline.length * 2.5),
        models,
        timeline,
        grass,
        last_updated: latestDate,
      };

      res.writeHead(200, { 'Content-Type': 'application/json' });
      return res.end(JSON.stringify(summary));
    } catch (err) {
      res.writeHead(500, { 'Content-Type': 'application/json' });
      return res.end(JSON.stringify({ error: err.message }));
    }
  }

  if (pathname === '/api/sessions') {
    try {
      const data = await executeCcusage(['session', '-j', '-O']);
      const rawSessions = data.session || data.sessions || [];
      const sessions = rawSessions.map((s) => ({
        id: s.sessionId || s.period || 'unknown',
        agent: s.agent || 'unknown',
        last_activity: s.metadata?.lastActivity || '',
        input_tokens: s.inputTokens || 0,
        output_tokens: s.outputTokens || 0,
        cache_read_tokens: s.cacheReadTokens || 0,
        cache_creation_tokens: s.cacheCreationTokens || 0,
        total_tokens: s.totalTokens || 0,
        total_cost: s.totalCost || 0,
        models_used: s.modelsUsed || [],
      }));

      const report = {
        sessions,
        total_sessions: sessions.length,
        total_cost: sessions.reduce((acc, s) => acc + s.total_cost, 0),
        total_tokens: sessions.reduce((acc, s) => acc + s.total_tokens, 0),
      };

      res.writeHead(200, { 'Content-Type': 'application/json' });
      return res.end(JSON.stringify(report));
    } catch (err) {
      res.writeHead(500, { 'Content-Type': 'application/json' });
      return res.end(JSON.stringify({ error: err.message }));
    }
  }

  if (pathname === '/api/info') {
    res.writeHead(200, { 'Content-Type': 'application/json' });
    return res.end(JSON.stringify({ ip: '127.0.0.1', port: PORT, url: `http://127.0.0.1:${PORT}` }));
  }

  // Serve static files from build/
  let filePath = path.join(buildDir, pathname === '/' ? 'index.html' : pathname);
  if (!fs.existsSync(filePath) || fs.statSync(filePath).isDirectory()) {
    filePath = path.join(buildDir, 'index.html');
  }

  const ext = path.extname(filePath);
  const contentType = mimeTypes[ext] || 'application/octet-stream';

  fs.readFile(filePath, (err, content) => {
    if (err) {
      res.writeHead(500);
      res.end('Error loading ' + pathname);
    } else {
      res.writeHead(200, { 'Content-Type': contentType });
      res.end(content);
    }
  });
});

server.listen(PORT, '127.0.0.1', () => {
  console.log(`Server listening on http://127.0.0.1:${PORT}`);
});
