const byId = id => document.getElementById(id);
const examples = {
  main: ['source', 'question', 'answer'].map(id => byId(id).innerHTML),
  lib: [
    `<b>pub fn</b> <strong>suffix</strong>(count: u32) -&gt; &amp;'static str {
    <b>match</b> count {
        <u>1</u> =&gt; <q>""</q>,
        _ =&gt; <q>"s"</q>,
    }
}`,
    'Why use an empty string here?',
    'A count of one needs the singular form. An empty suffix keeps “apple” unchanged. Every other count adds “s”.'
  ]
};
for (const button of document.querySelectorAll('[data-file]')) {
  button.onclick = () => {
    const file = button.dataset.file;
    for (const other of document.querySelectorAll('[data-file]')) {
      other.setAttribute('aria-pressed', String(other === button));
    }
    byId('path').textContent = 'src / ' + file + '.rs';
    ['source', 'question', 'answer'].forEach((id, i) => {
      byId(id).innerHTML = examples[file][i];
    });
  };
}

// Keep Releases as a working fallback when the public API is unavailable.
async function linkPreview() {
  const repo = 'seresht-labs/seresht-ide';
  const response = await fetch('https://api.github.com/repos/' + repo + '/releases?per_page=10');
  if (!response.ok) return;
  for (const release of await response.json()) {
    if (release.draft || !/^preview-\d+-\d+$/.test(release.tag_name)) continue;
    const asset = release.assets.find(item =>
      item.name === 'Seresht-Windows-x64.zip' && item.state === 'uploaded');
    if (!asset) continue;
    const button = byId('download');
    button.href = 'https://github.com/' + repo + '/releases/download/' + release.tag_name + '/' + asset.name;
    button.textContent = 'Download for Windows ↓';
    button.title = release.tag_name + ' · ' + (asset.size / 1048576).toFixed(1) + ' MiB';
    return;
  }
}
linkPreview().catch(() => {});
