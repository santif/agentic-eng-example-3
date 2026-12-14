// The build prepends the editable inputs from UC-001. Only the server decides.
const $ = selector => document.querySelector(selector);
const icons = {
  graph: '<rect x="2" y="9" width="6" height="6" rx="1.6"/><rect x="16" y="3" width="6" height="6" rx="1.6"/><rect x="16" y="15" width="6" height="6" rx="1.6"/><path d="M8 12h4m4-6h-2a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/>',
  list: '<path d="M8 6h13M8 12h13M8 18h13M3 6h.2M3 12h.2M3 18h.2"/>',
  bot: '<rect x="3" y="7" width="18" height="14" rx="4"/><path d="M12 7V3H9M8.5 13v2m7-2v2M1 12v3m22-3v3"/>',
  book: '<path d="M12 6v15c-2-3-6-3-10-3V3c5 0 8 0 10 3 2-3 5-3 10-3v15c-4 0-8 0-10 3Z"/>',
  layers: '<path d="m12 3 10 5-10 5L2 8zM2 12l10 5 10-5M2 16l10 5 10-5"/>',
  history: '<path d="M3 11a9 9 0 1 1 2 7M3 5v6h6m3-4v5l3 2"/>',
  reset: '<path d="M3 11a9 9 0 1 1 2 7M3 5v6h6"/>',
  play: '<path d="M6 4.5Q6 3 7.5 4L20 11q1.5 1 0 2L7.5 20Q6 21 6 19.5Z" fill="currentColor"/>',
  down: '<path d="m6 9 6 6 6-6"/>', plus: '<path d="M12 5v14M5 12h14"/>',
  close: '<path d="M6 6l12 12m0-12L6 18"/>',
  code: '<path d="m7 7-5 5 5 5M17 7l5 5-5 5M14 4l-4 16"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 16v-5m0-3h.1"/>',
  spark: '<path d="M10 3c1.4 7 2.6 8 9 9.5-6.4 1.4-7.6 2.6-9 9.5-1.4-6.9-2.6-8.1-9-9.5C7.4 11 8.6 10 10 3ZM19 2v6m-3-3h6"/>',
  research: '<circle cx="10.5" cy="10.5" r="7"/><path d="m16 16 5 5"/>',
  writing: '<path d="M14 5 19 10M4 15 16 3a2 2 0 0 1 3 0l2 2a2 2 0 0 1 0 3L9 20l-6 1z"/>',
  design: '<rect x="3" y="3" width="18" height="18" rx="3"/><circle cx="9" cy="9" r="1.6"/><path d="m21 14-4-3-10 10"/>',
  editing: '<rect x="5" y="4" width="14" height="18" rx="2"/><rect x="9" y="2" width="6" height="4" rx="1" fill="white"/><path d="m9 14 2 2 4-5"/>',
  done: '<circle cx="12" cy="12" r="9"/><path d="m8 12 3 3 5-6"/>',
  running: '<path d="M12 3a9 9 0 1 1-9 9M3.5 9l.5-1M7 5l1-.5"/>',
  pending: '<circle cx="12" cy="12" r="8.5" stroke-dasharray="2.4 3.1"/>',
  arrow: '<path d="M3 12h18m-6-6 6 6-6 6"/>',
};
function icon(name) {
  return `<svg aria-hidden="true" class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.85">${icons[name] || icons.layers}</svg>`;
}
document.querySelectorAll('[data-icon]').forEach(el => el.outerHTML = icon(el.dataset.icon));

function avatar(index) {
  const variant = index % 3;
  const parts = [
    '<path d="M28 19V9" stroke="currentColor" stroke-width="3"/><circle cx="28" cy="9" r="4" fill="currentColor"/>',
    '<path d="M13 24 8 12l13 7m22 5 5-12-13 7" fill="currentColor"/>',
    '<path d="M19 20 14 10m23 10 5-10" stroke="currentColor" stroke-width="3"/><g fill="currentColor"><circle cx="14" cy="10" r="3"/><circle cx="42" cy="10" r="3"/></g>',
  ];
  return `<svg class="avatar color-${variant}" aria-hidden="true" viewBox="0 0 56 56">
    <circle cx="28" cy="28" r="28" fill="var(--tint)"/>${parts[variant]}
    <rect x="6" y="26" width="44" height="12" rx="5" fill="currentColor"/>
    <rect x="10" y="16" width="36" height="30" rx="${variant === 1 ? 10 : 14}" fill="currentColor"/>
    <path d="M16 22q4-5 14-4" fill="none" stroke="white" stroke-opacity=".5" stroke-width="2.5" stroke-linecap="round"/>
    <rect x="14" y="23" width="28" height="17" rx="8.5" fill="#212039"/>
    <path d="M22 29v4m12-4v4" stroke="#fff" stroke-width="3.6" stroke-linecap="round"/>
    </svg>`;
}

const title = id => id.replaceAll('-', ' ').replace(/(^| )\w/g, c => c.toUpperCase());
const states = ['pending', 'running', 'done'];
const endpoint = '/api/assignments/next';
const runs = [];
let draft, current, request;
let graph = !matchMedia('(max-width: 760px)').matches;

function loadExample() {
  draft = structuredClone(examples[$('#scenario').value]);
  run();
}

function invalidate() {
  request?.abort();
  request = null;
  current = null;
  $('#run').disabled = false;
  render();
}

async function run() {
  request?.abort();
  const active = new AbortController();
  request = active;
  current = null;
  $('#run').disabled = true;
  render();
  const input = structuredClone(draft);
  const timer = setTimeout(() => active.abort(), 10000);
  try {
    const response = await fetch(endpoint, {
      method: 'POST', headers: {'Content-Type': 'application/json', Accept: 'application/json'},
      body: JSON.stringify(input), signal: active.signal,
    });
    const output = await response.json();
    if (active !== request) return;
    const assignment = output.decision === 'assign'
      && input.tasks.some(t => t.id === output.task)
      && input.agents.some(a => a.id === output.agent);
    const valid = response.ok
      ? assignment || ['wait', 'complete'].includes(output.decision)
      : ['invalid-snapshot', 'invalid-dependency', 'request-unreadable', 'unsupported-media-type'].includes(output.refusal);
    if (!valid) throw new Error('Unexpected response');
    current = {input, output, status: response.status};
    runs.unshift(current);
    runs.length = Math.min(runs.length, 20);
    $('#connection').textContent = 'API online';
    $('#connection').className = 'online';
  } catch {
    if (active !== request) return;
    current = {input, error: true};
    $('#connection').textContent = 'API unavailable';
    $('#connection').className = 'offline';
  } finally {
    clearTimeout(timer);
    if (active === request) {
      request = null;
      $('#run').disabled = false;
      render();
    }
  }
}

function taskCard(task, index) {
  const active = current?.output?.task === task.id;
  const skillIcon = ['research', 'writing', 'design', 'editing'].includes(task.skill) ? task.skill : 'layers';
  return `<div class="task ${active ? 'selected' : ''}" data-index="${index}">
    <button class="edit-task" aria-label="Edit task ${task.id}" title="Edit task ${task.id}">
      <span class="tile ${skillIcon}">${icon(skillIcon)}</span>
      <span class="task-name">${title(task.id)}</span>
    </button>
    <span class="requires">${title(task.skill)}</span>
    <label class="state ${task.state}">${icon(task.state)}${title(task.state)}${icon('down')}
      <select aria-label="State of ${task.id}">${states.map(s =>
        `<option value="${s}" ${s === task.state ? 'selected' : ''}>${title(s)}</option>`).join('')}</select>
    </label>
  </div>`;
}

function drawLinks() {
  const svg = $('#links');
  if (!svg) return;
  const origin = svg.getBoundingClientRect();
  const boxes = [...document.querySelectorAll('.task')].map(node => node.getBoundingClientRect());
  svg.innerHTML = draft.tasks.map((task, i) => task.after.map(id => {
    const a = boxes[draft.tasks.findIndex(t => t.id === id)], b = boxes[i];
    const x = a.right - origin.left, y = a.top + a.height / 2 - origin.top;
    const end = b.left - origin.left, bottom = b.top + b.height / 2 - origin.top;
    const mid = (x + end) / 2;
    return `<g class="${task.id === current?.output?.task ? 'highlight' : ''}">
      <path d="M${x} ${y} C${mid} ${y} ${mid} ${bottom} ${end} ${bottom}"/>
      <circle r="4" cx="${x}" cy="${y}"/><circle r="4" cx="${end}" cy="${bottom}"/></g>`;
  }).join('')).join('');
}

function renderTasks() {
  const board = $('#board');
  $('#task-count').textContent = draft.tasks.length;
  $('#graph').setAttribute('aria-pressed', graph);
  $('#list').setAttribute('aria-pressed', !graph);
  $('#add-task').disabled = draft.tasks.length >= 64;
  if (graph) {
    const depths = new Map(), columns = [];
    for (const [i, task] of draft.tasks.entries()) {
      const depth = Math.max(0, ...task.after.map(id => depths.get(id) + 1));
      depths.set(task.id, depth);
      (columns[depth] ??= []).push(taskCard(task, i));
    }
    board.className = 'canvas';
    board.innerHTML = `<div class="diagram"><svg id="links" aria-hidden="true"></svg>${columns.map(col =>
      `<div class="column">${col.join('')}</div>`).join('')}</div>`;
    observer.observe($('.diagram'));
    drawLinks();
  } else {
    board.className = 'rows';
    board.innerHTML = draft.tasks.map((task, index) => `<div class="row">
      ${taskCard(task, index)}<small>${task.after.length ? 'After ' + task.after.map(title).join(', ') : 'No prerequisites'}</small></div>`).join('');
  }
}
const observer = new ResizeObserver(drawLinks);

function renderAgents() {
  $('#agent-count').textContent = draft.agents.length;
  $('#add-agent').disabled = draft.agents.length >= 64;
  $('#agents').innerHTML = draft.agents.map((a, i) => `<div class="agent" data-index="${i}">
    <button class="edit-agent" aria-label="Edit agent ${a.id}" title="Edit agent ${a.id}">
      ${avatar(i)}<span class="name-skills"><strong>${title(a.id)}</strong>
      <span class="skills">${a.skills.map(s => `<span>${title(s)}</span>`).join('')}</span></span>
    </button>
    <button class="availability" role="switch" aria-label="Availability of ${a.id}" aria-checked="${a.available}">
      <span></span>${a.available ? 'Available' : 'Busy'}
    </button>
    </div>`).join('') || '<p class="empty">No agents yet. Add one to match a task.</p>';
}

function showDecision() {
  const out = current?.output;
  $('#json').disabled = !out;
  let symbol = icon('spark'), heading, text, action = '';
  if (request) {
    heading = 'Evaluating workflow…';
    text = 'Waiting for the scheduling decision.';
  } else if (!current) {
    heading = 'Workflow changed';
    text = 'Run the simulation to get a decision for these edits.';
  } else if (current.error) {
    heading = 'Unable to reach Relay';
    text = 'Your changes are still here. Check the connection and try again.';
    action = '<button class="button" id="retry">Try again</button>';
  } else if (out.refusal) {
    heading = 'Check your workflow';
    text = out.refusal === 'invalid-dependency'
      ? 'A running or finished task needs all its prerequisites done. Check the task states.'
      : 'Check the task and agent IDs, skills and dependencies.';
  } else if (out.decision === 'assign') {
    symbol = avatar(draft.agents.findIndex(a => a.id === out.agent));
    const task = draft.tasks.find(t => t.id === out.task);
    heading = `Assign <b>${title(out.task)}</b> to <b>${title(out.agent)}</b>`;
    text = `${title(out.agent)} is available and has the required ${task.skill} skill.`;
    action = `<button class="button" id="finish">${icon('done')}Mark task done</button>`;
  } else if (out.decision === 'wait') {
    symbol = icon('history');
    heading = 'Wait for ' + (out.reason === 'no-matching-agent' ? 'an available agent' : 'work in progress');
    text = out.reason === 'no-matching-agent' ? 'No available agent matches a ready task. Check skills and availability.'
      : 'Finish the running tasks before continuing.';
  } else {
    symbol = icon('done');
    heading = 'Workflow complete';
    text = 'Every task is done. Reset the workflow to try another run.';
  }
  $('#decision').innerHTML = `<div class="outcome">${symbol}<div><h3>${heading}</h3><p>${text}</p></div></div>${action}`;
}

function render() {
  observer.disconnect();
  renderTasks();
  renderAgents();
  showDecision();
}

const dialog = $('#dialog');
function openDialog(heading, content) {
  $('#dialog-title').textContent = heading;
  $('#dialog-content').innerHTML = content;
  if (!dialog.open) dialog.showModal();
}

function inspect(record) {
  openDialog('Run details', `<code>POST ${endpoint}</code>
    <h3>Request</h3><pre id="input"></pre><h3>Response · HTTP ${record.status}</h3><pre id="output"></pre>`);
  $('#input').textContent = JSON.stringify(record.input, null, 2);
  $('#output').textContent = JSON.stringify(record.output, null, 2);
}

function edit(kind, index) {
  const task = kind === 'task';
  const collection = task ? draft.tasks : draft.agents;
  const item = collection[index];
  const earlier = draft.tasks.slice(0, index);
  const used = item && task && draft.tasks.some(t => t.after.includes(item.id));
  const fields = task ? `
    <label>Required skill<input name="skill" required value="${item?.skill ?? ''}" maxlength="48"></label>
    <label>State<select name="state">${states.map(s =>
      `<option value="${s}" ${item?.state === s ? 'selected' : ''}>${title(s)}</option>`).join('')}</select></label>
    <fieldset><legend>Prerequisites</legend>${earlier.map(t =>
      `<label><input type="checkbox" name="after" value="${t.id}" ${item?.after.includes(t.id) ? 'checked' : ''}>${title(t.id)}</label>`
    ).join('') || '<small>Only earlier tasks can be prerequisites.</small>'}</fieldset>`
    : `<label>Skills<input name="skills" required value="${item?.skills.join(', ') ?? ''}" placeholder="writing, editing"></label>
       <small>Enter up to 16 unique skills, separated by commas.</small>
       <label class="check"><input type="checkbox" name="available" ${item?.available === false ? '' : 'checked'}>Available for new work</label>`;
  openDialog((item ? 'Edit' : 'Add') + ' ' + kind, `<form id="edit">
    <label>${title(kind)} ID<input name="id" autofocus required maxlength="48" value="${item?.id ?? ''}" placeholder="${task ? 'write-article' : 'nova'}"></label>
    <small>Use lowercase letters, digits and hyphens for IDs and skills.</small>
    ${fields}
    ${used ? '<small>Remove this task from other prerequisites before deleting it.</small>' : ''}
    <p id="error" role="alert"></p>
    <div class="actions">
      ${item ? `<button class="remove" type="button" ${used || (task && collection.length === 1) ? 'disabled' : ''}>Delete</button>` : ''}
      <button type="button" class="button cancel">Cancel</button>
      <button type="submit" class="button primary">${item ? 'Save changes' : 'Add ' + kind}</button>
    </div></form>`);
  const form = $('#edit');
  $('.cancel').onclick = () => dialog.close();
  if (item) $('.remove').onclick = () => {
    collection.splice(index, 1);
    dialog.close();
    invalidate();
  };
  form.onsubmit = event => {
    event.preventDefault();
    const data = new FormData(form);
    const id = data.get('id').trim();
    const skills = data.get(task ? 'skill' : 'skills').split(',').map(s => s.trim());
    const error = $('#error');
    if (![id, ...skills].every(s => /^[a-z0-9-]{1,48}$/.test(s)) || (task && skills.length !== 1)) {
      error.textContent = 'Use 1–48 lowercase letters, digits or hyphens per ID or skill.';
      return;
    }
    if (collection.some(other => other !== item && other.id === id)) {
      error.textContent = 'That ID is already in use.';
      return;
    }
    if (skills.length > 16 || new Set(skills).size !== skills.length) {
      error.textContent = 'Enter up to 16 distinct skills.';
      return;
    }
    if (item && task && item.id !== id) {
      for (const t of draft.tasks) t.after = t.after.map(dep => dep === item.id ? id : dep);
    }
    collection[index] = task
      ? {id, skill: skills[0], state: data.get('state'), after: data.getAll('after')}
      : {id, skills, available: data.has('available')};
    dialog.close();
    invalidate();
  };
}

$('#board').onclick = event => {
  const button = event.target.closest('.edit-task');
  if (button) edit('task', +button.closest('.task').dataset.index);
};
$('#board').onchange = event => {
  const index = +event.target.closest('.task').dataset.index;
  draft.tasks[index].state = event.target.value;
  invalidate();
  $(`.task[data-index="${index}"] select`).focus();
};
$('#agents').onclick = event => {
  const button = event.target.closest('button');
  if (!button) return;
  const index = +button.closest('.agent').dataset.index;
  if (button.matches('.edit-agent')) return edit('agent', index);
  draft.agents[index].available = !draft.agents[index].available;
  invalidate();
  $(`.agent[data-index="${index}"] .availability`).focus();
};
$('#decision').onclick = event => {
  if (event.target.closest('#finish')) {
    draft.tasks.find(t => t.id === current.output.task).state = 'done';
    run();
  } else if (event.target.closest('#retry')) run();
};
$('#history').onclick = () => {
  openDialog('Run history', runs.length ? '<p>Last 20 responses in this tab. Select one to inspect its JSON.</p>' +
    runs.map((record, index) => `<button class="record" data-run="${index}">
    <span>${index === 0 ? 'Latest' : '#' + (runs.length - index)}</span>
    ${title(record.output.decision || record.output.refusal)} · ${record.input.tasks.length} tasks ${icon('arrow')}</button>`).join('')
    : '<p>No responses yet. Run a simulation to get started.</p>');
  document.querySelectorAll('.record').forEach(row => row.onclick = () => inspect(runs[row.dataset.run]));
};
$('#guide').onclick = () => openDialog('Simulator guide', `
  <h3>1. Set the workflow</h3><p>Choose an example. Select a task name to edit its skill or prerequisites. Change its state using the status menu. List view shows the priority order.</p>
  <h3>2. Set agent availability</h3><p>Choose a name to change skills, or toggle availability. A task can only start when all its prerequisites are done.</p>
  <h3>3. Run the simulation</h3><p>Relay selects the first feasible task and the first available agent with its skill. It can also ask you to wait or report completion.</p>
  <h3>4. Try the next step</h3><p>Mark task done simulates completion and submits the updated snapshot. Reset restores the example. Reloading clears your history.</p>`);
$('#json').onclick = () => inspect(current);
$('#close').onclick = () => dialog.close();
$('#scenario').onchange = loadExample;
$('#reset').onclick = loadExample;
$('#run').onclick = async () => {
  await run();
  if (current) $('.result').scrollIntoView({block: 'nearest'});
};
$('#add-task').onclick = () => edit('task', draft.tasks.length);
$('#add-agent').onclick = () => edit('agent', draft.agents.length);
$('#graph').onclick = () => { graph = true; render(); };
$('#list').onclick = () => { graph = false; render(); };
loadExample();
