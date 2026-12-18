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
