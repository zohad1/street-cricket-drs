import AxeBuilder from '@axe-core/playwright';
import { expect, type Page, test } from '@playwright/test';

const street = (page: Page) => page.locator('#street');
const decision = (page: Page) =>
  street(page).getByRole('region', { name: 'The decision' }).getByRole('status');

async function openSample(page: Page) {
  await page.goto('/');
  await street(page).getByRole('button', { name: 'Try it with a sample film' }).click();
  await expect(street(page).getByText('1 of 3.')).toBeVisible();
}

async function markBoth(page: Page) {
  await street(page).getByRole('button', { name: 'Now exactly' }).click();
  await street(page).getByRole('button', { name: 'Now the other end' }).click();
  await expect(street(page).getByText('This fits.')).toBeVisible();
  await street(page).getByRole('button', { name: 'The corners are right' }).click();
}

async function judgeSample(page: Page) {
  await openSample(page);
  await markBoth(page);
  await street(page).getByRole('button', { name: 'Judge this ball' }).click();
  await expect(decision(page)).toHaveText('Not out', { timeout: 40_000 });
}

test('a film is judged, and the answers of the players count', async ({ page }) => {
  await judgeSample(page);
  await expect(street(page).getByText('It met the batter outside off stump')).toBeVisible();
  await expect(street(page).getByText('The phone was moved')).toHaveCount(0);
  await street(page).getByLabel('It touched the bat first').check();
  await expect(street(page).getByText('It touched the bat first, so it cannot be')).toBeVisible();
  const { violations } = await new AxeBuilder({ page }).include('#street').analyze();
  expect(violations).toEqual([]);
  await street(page).getByRole('button', { name: 'Next ball' }).click();
  await expect(street(page).getByRole('listitem').filter({ hasText: 'Not out' })).toBeVisible();
});

test('a wicket is pulled as a whole, then by its corners', async ({ page }) => {
  await openSample(page);
  const style = (name: string) =>
    street(page)
      .getByRole('button', { name })
      .evaluate((grip) => [grip.style.left, grip.style.top].map(Number.parseFloat));
  const [before = 0] = await style("Batter's end.");
  await street(page).getByRole('button', { name: "Batter's end." }).press('ArrowRight');
  const [after = 0] = await style("Batter's end.");
  expect(after).toBeCloseTo(before + 100 / 1280, 3);
  await street(page).getByRole('button', { name: 'Now exactly' }).click();
  await street(page).getByRole('button', { name: 'Now the other end' }).click();
  await expect(street(page).getByText('This fits.')).toBeVisible();
  const corner = street(page).getByRole('button', { name: "Batter's end, foot, left" });
  await corner.scrollIntoViewIfNeeded();
  const box = await corner.boundingBox();
  if (!box) throw new Error('The corner is not there.');
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(box.x - 130, box.y - 170, { steps: 4 });
  await page.mouse.up();
  await expect(street(page).getByText(/No camera can see|do not fit well/)).toBeVisible();
  const { violations } = await new AxeBuilder({ page }).include('#street').analyze();
  expect(violations).toEqual([]);
});

test('somebody marks the ball by hand', async ({ page }) => {
  await judgeSample(page);
  await street(page).getByRole('button', { name: 'Mark the ball by hand' }).click();
  const judge = street(page).getByRole('button', { name: /more to go|Judge with/ });
  await expect(judge).toBeDisabled();
  const picture = street(page).locator('canvas').first();
  await picture.focus();
  for (let i = 1; i <= 5; i++) {
    await picture.press('Enter');
    const left = i < 5 ? `${5 - i} more to go` : 'Judge with 5 marks';
    await expect(judge).toHaveText(left);
    // The next picture comes by itself.
    await page.waitForTimeout(300);
  }
  // A ball that stands still in the air is no bowled ball, and the engine must not say "out".
  await judge.click();
  await expect(street(page).getByRole('button', { name: 'Next ball' })).toBeVisible();
  await expect(street(page).getByText('Hitting')).toHaveCount(0);
});

/** The sample film plays as if it were the camera of the phone. */
async function openCamera(page: Page) {
  await page.addInitScript(() => {
    navigator.mediaDevices.getUserMedia = async () => {
      const ball = document.createElement('video');
      Object.assign(ball, { src: '/sample.webm', muted: true, preload: 'auto' });
      const phone = { ball, moved: 0 };
      Object.assign(window, { phone });
      await new Promise((ready) => ball.addEventListener('canplaythrough', ready, { once: true }));
      const canvas = document.createElement('canvas');
      [canvas.width, canvas.height] = [1280, 720];
      const pencil = canvas.getContext('2d');
      setInterval(() => pencil?.drawImage(ball, phone.moved, 0), 1000 / 60);
      return canvas.captureStream(30);
    };
  });
  // The sample knows where the corners are.
  await openSample(page);
  await street(page).getByRole('button', { name: 'Back' }).click();
  await street(page).getByRole('button', { name: 'Open the camera' }).click();
  await markBoth(page);
  await expect(street(page).getByRole('button', { name: 'Howzat!' })).toBeEnabled({
    timeout: 20_000,
  });
}

type Phone = { phone: { ball: HTMLVideoElement; moved: number } };

test('a camera is watched, and an appeal is judged', async ({ page }) => {
  await openCamera(page);
  await page.evaluate(async () => {
    const { ball } = (window as unknown as Phone).phone;
    await ball.play();
    await new Promise((ended) => ball.addEventListener('ended', ended, { once: true }));
  });
  await street(page).getByRole('button', { name: 'Howzat!' }).click();
  await expect(decision(page)).toHaveText(/Not out|Too close|Not seen/, { timeout: 40_000 });
  await expect(street(page).getByText('The phone was moved')).toHaveCount(0);
});

test('a phone that was moved a little is noticed', async ({ page }) => {
  await openCamera(page);
  await expect(street(page).getByText('Watching.')).toBeVisible();
  await page.evaluate(() => {
    (window as unknown as Phone).phone.moved = 5;
  });
  await expect(street(page).getByText('The phone moved. Mark the wickets again.')).toBeVisible({
    timeout: 20_000,
  });
});

test('a closed camera is explained', async ({ page }) => {
  await page.addInitScript(() => {
    navigator.mediaDevices.getUserMedia = () => Promise.reject(new Error('No.'));
  });
  await page.goto('/');
  await street(page).getByRole('button', { name: 'Open the camera' }).click();
  await expect(street(page).getByRole('alert')).toContainText('The camera did not open');
});
