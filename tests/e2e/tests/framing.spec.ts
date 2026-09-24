import { test, expect } from '../helpers/fixtures';

import { mapPin } from '../helpers/map';
import { HIGHLIGHT_FILL, WORLD_VIEW_BOX, dueState, seed } from '../helpers/state';

/**
 * Representative-country render smoke. The regional-zoom framing *math* is
 * exhaustively unit-tested in `map.rs`; this only proves the SVG actually renders
 * in a real browser — one highlighted country, zoomed off the world view — for
 * the shapes past framing regressions targeted (large: Canada/Australia; split:
 * Indonesia; issues 10/14/15/21). Kiribati's antimeridian frame gets its own
 * test below, since for that shape *where* the window lands is the whole point.
 */
for (const code of ['CAN', 'AUS', 'IDN']) {
  test(`the map renders a zoomed, highlighted frame for ${code}`, async ({ page }) => {
    await seed(page, dueState([code]));
    await page.getByRole('button', { name: 'Start · 1 cards' }).click();

    // Each of the three wrap copies draws the highlighted country once. The SVG
    // renders a beat after the route mounts and the copies can attach across
    // frames, so let the web-first count auto-retry until all three are present
    // before reading the viewBox — a plain querySelectorAll snapshot would race.
    const highlight = page.locator(`svg path[fill="${HIGHLIGHT_FILL}"]`);
    await expect(highlight).toHaveCount(3);

    const viewBox = await highlight
      .first()
      .evaluate((path) => path.closest('svg')?.getAttribute('viewBox') ?? null);

    expect(viewBox).not.toBeNull();
    expect(viewBox).not.toBe(WORLD_VIEW_BOX);
  });
}

test("Kiribati's frame and pin land in the Pacific, not off West Africa", async ({ page }) => {
  // Kiribati is the one Deck entity whose framing islands straddle ±180°: the
  // Gilberts (≈173°E) and the Line Islands (≈157°W). Its asset bbox therefore
  // runs past +180 and the far side is drawn from the +360° wrap copy. When the
  // bbox came back antimeridian-inverted instead, the frame centred on the
  // midpoint of the other arc — the Gulf of Guinea — and the pin fell a whole
  // period outside the window. Only a real render proves the pin lands on screen.
  await seed(page, dueState(['KIR']));
  await page.getByRole('button', { name: 'Start · 1 cards' }).click();
  await expect(page.locator(`svg path[fill="${HIGHLIGHT_FILL}"]`)).toHaveCount(3);

  const viewBox = await page
    .locator(`svg path[fill="${HIGHLIGHT_FILL}"]`)
    .first()
    .evaluate((path) => path.closest('svg')?.getAttribute('viewBox') ?? '');
  const [minX, , width] = viewBox.split(' ').map(Number);
  const centreLon = minX + width / 2;
  expect(centreLon).toBeGreaterThan(180); // past the seam, not ≈ 8°E
  expect(centreLon).toBeLessThan(210);

  await page.getByRole('button', { name: 'Tap to reveal' }).click();
  const pin = mapPin(page);
  await expect(pin).toHaveClass(/animate-pin-drop/);
  await expect(pin).toBeInViewport();
});
