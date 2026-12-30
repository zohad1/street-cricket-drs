import AxeBuilder from '@axe-core/playwright';
import { expect, type Page, test } from '@playwright/test';

const out = (page: Page) => page.getByRole('button', { name: 'Out', exact: true });
const decision = (page: Page) => page.getByRole('region', { name: 'The decision' });

test('a visitor umpires a ball, and sees what the phone and the truth say', async ({ page }) => {
  await page.goto('/');
  await expect(out(page)).toBeEnabled({ timeout: 40_000 });
  await expect(decision(page)).toHaveCount(0);
  await out(page).click();
  await expect(decision(page).getByRole('status')).toHaveText('Out');
  await expect(decision(page)).toContainText('Hitting');
  await expect(page.getByRole('heading', { name: 'The truth: out' })).toBeVisible();
  await expect(page.getByText('Right of 1: you 1, phone 1')).toBeVisible();
  await page.getByRole('button', { name: 'Next ball' }).click();
  await expect(decision(page)).toHaveCount(0);
});

test('a link opens the same ball for a friend', async ({ page }) => {
  await page.goto('/?ball=8');
  await expect(out(page)).toBeEnabled({ timeout: 40_000 });
  await page.getByRole('button', { name: 'Not out' }).click();
  await expect(decision(page).getByRole('status')).toHaveText('Not out');
  await expect(page.getByRole('heading', { name: 'The truth: not out' })).toBeVisible();
});

test('a visitor bowls a ball far outside leg, and it is not out', async ({ page }) => {
  await page.goto('/');
  await expect(out(page)).toBeEnabled({ timeout: 40_000 });
  await page.getByText('Bowl a ball of your own').click();
  await page.getByLabel('Beside the middle').fill('0.4');
  await page.getByRole('button', { name: 'Bowl it' }).click();
  await expect(out(page)).toBeDisabled();
  await expect(out(page)).toBeEnabled({ timeout: 40_000 });
  await out(page).click();
  await expect(page.getByRole('heading', { name: 'The truth: not out' })).toBeVisible();
  await expect(decision(page).getByRole('status')).not.toHaveText('Out');
});

test('the page is accessible, and nothing is wider than the screen', async ({ page }) => {
  await page.goto('/');
  await expect(out(page)).toBeEnabled({ timeout: 40_000 });
  await out(page).click();
  await expect(decision(page)).toBeVisible();
  const { violations } = await new AxeBuilder({ page }).analyze();
  expect(violations).toEqual([]);
  const wider = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(wider).toBe(0);
});
