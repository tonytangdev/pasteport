// Draws what src/adapters/window.rs tells it and says what was clicked.
// It decides nothing.
const page = document.getElementById('window');
const login = document.getElementById('login');
const help = document.getElementById('help');
// Long enough to see that a question has appeared under the pointer.
const BEFORE_ANSWERING_MILLIS = 700;
let shown = {};

const say = (what) => window.ipc.postMessage(what);

// Names come from strangers: they are only ever set as text.
function show(now) {
  const isNew = now.stage !== shown.stage || now.code !== shown.code;
  shown = now;
  page.dataset.stage = now.stage;
  document.querySelectorAll('[data-for]').forEach((part) => {
    part.hidden = !part.dataset.for.split(' ').includes(now.stage);
  });
  document.querySelectorAll('[data-text]').forEach((part) => {
    part.textContent = now[part.dataset.text];
  });
  document.querySelectorAll('[data-if]').forEach((part) => { part.hidden = !now[part.dataset.if]; });
  document.querySelectorAll('[data-unless]').forEach((part) => { part.hidden = !!now[part.dataset.unless]; });
  login.checked = now.login === 'on';
  const code = document.getElementById('code');
  code.textContent = `${now.code.slice(0, 3)} ${now.code.slice(3)}`;
  code.setAttribute('aria-label', [...now.code].join(' '));
  if (isNew && now.stage === 'comparing') {
    const answers = document.querySelectorAll('.answers button');
    answers.forEach((button) => { button.disabled = true; });
    setTimeout(() => answers.forEach((button) => { button.disabled = false; }), BEFORE_ANSWERING_MILLIS);
  }
}

document.querySelectorAll('[data-say]').forEach((button) => {
  // With the code that was on screen: another phone may have called since.
  button.addEventListener('click', () => say(`${button.dataset.say} ${shown.code}`.trim()));
});
login.addEventListener('change', () => say('login'));
help.addEventListener('click', () => {
  const helping = document.getElementById('helping');
  helping.hidden = !helping.hidden;
  help.setAttribute('aria-expanded', String(!helping.hidden));
});
addEventListener('keydown', (event) => {
  // The agent has no menu bar that would bring the second one.
  if (event.key === 'Escape' || (event.metaKey && event.key === 'w')) say('close');
});
addEventListener('contextmenu', (event) => event.preventDefault());
say('ready');
