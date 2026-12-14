import {strict as assert} from 'node:assert';
import {readFileSync} from 'node:fs';
import {chromium} from 'playwright';

const baseURL = process.argv[2];
assert.match(baseURL, /^http:\/\/127\.0\.0\.1:\d+$/, 'Use a loopback server with an explicit port');
const cases = JSON.parse(readFileSync('kb/UC-001.cases.json'));
const expected = id => cases.find(c => c.id === id);
const acceptance = readFileSync('kb/simulator.md', 'utf8').match(/UI-001-[A-Z]\b/g);
const browser = await chromium.launch();

async function exercise(width) {
  const page = await browser.newPage({baseURL, viewport: {width, height: 844}});
  page.setDefaultTimeout(5000);
  const errors = [];
  const covered = [];
  page.on('pageerror', e => errors.push(e.message));
  const button = name => page.getByRole('button', {name, exact: true});
  const click = name => button(name).click();
  const select = (label, value) => page.getByLabel(label, {exact: true}).selectOption(value);
  const decision = text => page.getByRole('heading', {name: text, exact: true}).waitFor();
  const check = async id => {
    assert.deepEqual(errors, []);
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
    covered.push(id);
    console.log(`[OK] ${id} at ${width}px`);
  };

  // Capture the actual browser exchange. The expected decision never comes from the UI.
  async function exchange(action, output, input, status = 200) {
    const [response] = await Promise.all([
      page.waitForResponse(r => r.url() === baseURL + '/api/assignments/next' && r.request().method() === 'POST'),
      action(),
    ]);
    assert.equal(response.status(), status);
    if (input) assert.deepEqual(response.request().postDataJSON(), input);
    assert.deepEqual(await response.json(), output);
    await page.locator('#json:enabled').waitFor();
  }
  const start = expected('content-pipeline');
  const retry = () => click('Run simulation');
  const reset = () => exchange(() => click('Reset workflow'), start.output, start.input);
  const toggle = () => page.getByRole('switch', {name: 'Availability of nova'}).click();

  try {
    await exchange(() => page.goto('/'), start.output, start.input);
    await decision('Assign Write Article to Nova');
    assert.equal(await page.getByRole('switch').count(), 3);
    assert.equal(await page.locator('.task').count(), 4);
    await click('View JSON');
    assert.deepEqual(JSON.parse(await page.locator('#input').innerText()), start.input);
    assert.deepEqual(JSON.parse(await page.locator('#output').innerText()), start.output);
    await page.keyboard.press('Escape');
    await check('UI-001-A');

    await toggle();
    await decision('Workflow changed');
    assert.equal(await button('View JSON').isDisabled(), true);
    await exchange(retry, {decision:'wait', reason:'no-matching-agent'});
    await decision('Wait for an available agent');
    await toggle();
    await exchange(retry, start.output, start.input);
    await check('UI-001-B');

    await exchange(() => click('Mark task done'), {decision:'wait', reason:'work-in-progress'});
    await decision('Wait for work in progress');
    await select('State of design-cover', 'done');
    await exchange(retry, {decision:'assign', task:'review-content', agent:'nova'});
    await decision('Assign Review Content to Nova');
    await exchange(() => click('Mark task done'), {decision:'complete'});
    await decision('Workflow complete');
    await check('UI-001-C');

    await reset();
    await click('List view');
    await select('State of research-topic', 'pending');
    await exchange(retry, {refusal:'invalid-dependency'}, null, 422);
    await decision('Check your workflow');
    await select('State of research-topic', 'done');
    await click('Edit task write-article');
    await page.getByLabel('Required skill').fill('translation');
    await click('Save changes');
    await click('Add agent');
    await page.getByLabel('Agent ID').fill('nova');
    await page.getByLabel('Skills', {exact:true}).fill('translation');
    await page.getByRole('dialog').getByRole('button', {name:'Add agent'}).click();
    await page.getByText('That ID is already in use.').waitFor();
    await page.getByLabel('Agent ID').fill('iris');
    await page.getByRole('dialog').getByRole('button', {name:'Add agent'}).click();
    await click('Graph view');
    await exchange(retry, {decision:'assign', task:'write-article', agent:'iris'});
    await decision('Assign Write Article to Iris');
    await click('Add task');
    await page.getByLabel('Task ID').fill('publish');
    await page.getByLabel('Required skill').fill('writing');
    await page.getByLabel('Review Content').check();
    await page.getByRole('dialog').getByRole('button', {name:'Add task'}).click();
    await click('List view');
    await page.getByText('After Review Content', {exact:true}).waitFor();
    await click('Edit task publish');
    await click('Delete');
    await click('Edit agent iris');
    await click('Delete');
    await exchange(retry, {decision:'wait', reason:'no-matching-agent'});
    await check('UI-001-D');

    for (const id of ['independent-work', 'one-prerequisite-running', 'no-agents', 'workflow-complete', 'content-pipeline']) {
      const sample = expected(id);
      await exchange(() => select('Example workflow', id), sample.output, sample.input);
    }
    await click('Run history');
    await page.locator('.record').nth(1).click();
    assert.deepEqual(JSON.parse(await page.locator('#output').innerText()), {decision:'complete'});
    await click('Close');
    await toggle();
    await reset();
    await check('UI-001-E');

    await page.context().setOffline(true);
    await retry();
    await decision('Unable to reach Relay');
    await page.context().setOffline(false);
    await exchange(() => click('Try again'), start.output, start.input);
    let intercepted;
    const pending = new Promise(resolve => { intercepted = resolve; });
    const pattern = '**/api/assignments/next';
    await page.route(pattern, route => intercepted(route), {times:1});
    await retry();
    const route = await pending;
    await toggle();
    await route.continue();
    await decision('Workflow changed');
    await exchange(retry, {decision:'wait', reason:'no-matching-agent'});
    await check('UI-001-F');
    assert.deepEqual(covered, acceptance);
  } catch (error) {
    await page.screenshot({path: `target/ui-failure-${width}.png`, fullPage:true});
    throw error;
  } finally {
    await page.close();
  }
}

try {
  for (const width of [1280, 390]) await exercise(width);
} finally {
  await browser.close();
}
