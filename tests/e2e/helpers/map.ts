/**
 * Locators for the Review map's overlay nodes (`src/map.rs`, `src/map/loupe.rs`).
 */
import type { Locator, Page } from '@playwright/test';

/**
 * The main-map reveal pin: a direct child of the outer map `<svg>`. A loupe Card
 * also carries a pin inside the lens, so a bare `getByText('📍')` matches two.
 */
export function mapPin(page: Page): Locator {
  return page.locator('svg > text', { hasText: '📍' });
}

/** The loupe group — present for every framed Card, shown only for a speck. */
export function loupe(page: Page): Locator {
  return page.locator('#loupe');
}
