import { test, expect } from '../helpers/fixtures';

import { SCHEMA_VERSION, seed, statValue, type ReviewState } from '../helpers/state';

/**
 * The local day rolling over under a Home the user never left. Home derives its
 * counts from `(store, today)`; before `clock::use_today_provider` the date was
 * read once at mount, so a Home open across midnight — or backgrounded overnight
 * — kept yesterday's numbers until the app was force-quit.
 *
 * Playwright's clock API fakes `Date` and `setTimeout` in the page, which is
 * exactly what the wasm build reads for both halves: `jiff` for the date, the
 * `gloo-timers` poll for the tick. Dates here are absolute (not `isoDate`
 * offsets) because the seeding runs in Node against the real clock while the app
 * runs against the fake one.
 */
const BEFORE_MIDNIGHT = new Date(2030, 0, 1, 23, 59, 0);

/** One seen card, due the day *after* {@link BEFORE_MIDNIGHT}. */
const dueTomorrow: ReviewState = {
  schema_version: SCHEMA_VERSION,
  settings: { new_cards_per_day: 0 },
  cards: {
    FRA: {
      stability: 5,
      difficulty: 5,
      due: '2030-01-02',
      last_review: '2029-12-30',
      introduced_on: '2029-12-01',
    },
  },
};

test('the due count follows the day rolling over under an open Home', async ({ page }) => {
  await page.clock.install({ time: BEFORE_MIDNIGHT });
  await seed(page, dueTomorrow);

  await expect(statValue(page, 'Reviews due')).toHaveText('0');
  await expect(page.getByRole('button', { name: /^Start/ })).toHaveCount(0);

  // Past local midnight, without touching the app: the poll re-reads the date.
  await page.clock.fastForward('02:00');

  await expect(statValue(page, 'Reviews due')).toHaveText('1');
  await expect(page.getByRole('button', { name: 'Start · 1 cards' })).toBeVisible();
});
