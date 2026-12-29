const form = document.getElementById('add-form');
const magnetInput = document.getElementById('magnet');
const status = document.getElementById('status');
const library = document.getElementById('library');

form.addEventListener('submit', async (e) => {
  e.preventDefault();
  const magnet = magnetInput.value.trim();
  if (!magnet) return;

  status.textContent = 'Adding torrent...';
  try {
    const res = await fetch('/api/add', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ magnet }),
    });
    const data = await res.json();
    if (data.ok) {
      status.textContent = 'Torrent added. Downloading...';
      magnetInput.value = '';
      refreshLibrary();
    } else {
      status.textContent = 'Error: ' + (data.error || 'unknown');
    }
  } catch (err) {
    status.textContent = 'Error: ' + err.message;
  }
});

function formatBytes(bytes) {
  if (bytes == null) return '—';
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let i = 0;
  let v = bytes;
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024;
    i++;
  }
  return v.toFixed(1) + ' ' + units[i];
}

async function loadFiles(id) {
  try {
    const res = await fetch(`/rqbit/torrents/${id}`);
    if (!res.ok) return [];
    const data = await res.json();
    return data.files || [];
  } catch {
    return [];
  }
}

async function refreshLibrary() {
  try {
    const res = await fetch('/rqbit/torrents');
    const data = await res.json();
    const torrents = data.torrents || [];

    const htmlParts = [];
    for (const t of torrents) {
      const id = t.id != null ? t.id : t.info_hash;
      const stats = t.stats || {};
      const total = stats.total_bytes || 0;
      const done = stats.progress_bytes || 0;
      const pct = total > 0 ? Math.min(100, (done / total) * 100) : 0;
      const state = stats.state || 'unknown';

      const files = await loadFiles(id);
      const filesHtml = files.map((f, idx) => {
        const fid = idx;
        const fname = f.name || `File ${fid}`;
        const isMedia = /\.(mp4|webm|mkv|mov|mp3|m4a|wav|flac|ogg|m3u8)$/i.test(fname);
        const streamUrl = `/rqbit/torrents/${id}/stream/${fid}`;
        return `
          <div class="file-row">
            <span class="file-name">${fname}</span>
            <span class="file-size">${formatBytes(f.length)}</span>
            ${isMedia ? `<a class="play-btn" href="${streamUrl}" target="_blank">▶ Play</a>` : ''}
          </div>
        `;
      }).join('');

      htmlParts.push(`
        <div class="card">
          <h3>${t.name || 'Unnamed torrent'}</h3>
          <div class="meta">${t.info_hash || id}</div>
          <div class="progress-bar"><div class="progress-fill" style="width:${pct.toFixed(1)}%"></div></div>
          <div class="meta">${pct.toFixed(1)}% • ${formatBytes(done)} / ${formatBytes(total)} • ${state}</div>
          <div class="files">${filesHtml || '<div class="meta">Waiting for metadata...</div>'}</div>
        </div>
      `);
    }

    library.innerHTML = htmlParts.join('');
  } catch (err) {
    // ignore transient errors while server restarts
  }
  setTimeout(refreshLibrary, 2500);
}

refreshLibrary();