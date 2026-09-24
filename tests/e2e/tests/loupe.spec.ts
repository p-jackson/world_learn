import { test, expect } from '../helpers/fixtures';

import { loupe, mapPin } from '../helpers/map';
import { HIGHLIGHT_FILL, dueState, seed } from '../helpers/state';

/**
 * The loupe for tiny entities. Which Entities get one is unit-tested in
 * `map/loupe.rs`; this proves the lens is shown in a real browser, looks into a
 * map copy, and that the reveal pin drops inside the lens rather than on the
 * few-point speck.
 *
 * The loupe's nodes are always present for a framed Card (Dioxus #2274) and
 * toggle `display`. Chrome still reports a bounding box for a `display: none`
 * SVG group, so Playwright's `toBeVisible`/`toBeHidden` can't tell the two
 * states apart — the computed `display` is asserted instead.
 */
test('a speck gets a loupe, with the reveal pin inside the lens', async ({ page }) => {
  await seed(page, dueState(['AIA']));
  await page.getByRole('button', { name: 'Start · 1 cards' }).click();

  await expect(loupe(page)).toHaveCSS('display', 'inline');
  const lensMap = loupe(page).locator('use');
  await expect(lensMap).toHaveAttribute('href', '#wm-wrap-main');
  // The map's boundary stroke rule doesn't reach `<use>` clones; without its own
  // stroke the lens draws no borders — St-Martin / Sint Maarten would merge.
  await expect(lensMap).toHaveCSS('stroke', 'rgb(85, 105, 127)');
  await expect(lensMap).toHaveAttribute('stroke-width', /^[\d.]+$/);

  await page.getByRole('button', { name: 'Tap to reveal' }).click();
  const lensPin = loupe(page).getByText('📍');
  await expect(lensPin).toHaveClass(/animate-pin-drop/);
  await expect(mapPin(page)).toHaveClass(/opacity-0/);

  // The pin's point (bottom-centre of the glyph) lands inside the lens.
  const lens = await loupe(page).locator('svg').boundingBox();
  const pin = await lensPin.boundingBox();
  expect(lens).not.toBeNull();
  expect(pin).not.toBeNull();
  const x = pin!.x + pin!.width / 2;
  const y = pin!.y + pin!.height;
  expect(x).toBeGreaterThan(lens!.x);
  expect(x).toBeLessThan(lens!.x + lens!.width);
  expect(y).toBeGreaterThan(lens!.y);
  expect(y).toBeLessThan(lens!.y + lens!.height);
});

test('a Japan-sized entity gets no loupe and keeps its pin on the map', async ({ page }) => {
  await seed(page, dueState(['JPN']));
  await page.getByRole('button', { name: 'Start · 1 cards' }).click();
  await expect(page.locator(`svg path[fill="${HIGHLIGHT_FILL}"]`)).toHaveCount(3);

  await expect(loupe(page)).toHaveCSS('display', 'none');
  await page.getByRole('button', { name: 'Tap to reveal' }).click();
  await expect(mapPin(page)).toHaveClass(/animate-pin-drop/);
});
