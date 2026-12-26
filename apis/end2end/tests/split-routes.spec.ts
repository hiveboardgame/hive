import { expectHydrated } from "../support/browser/hydration";
import { test, expect } from "../support/fixtures";
import { activate } from "../support/gestures";

const gameplayModule = /\/pkg\/split_render_game_[^/]+\.wasm$/;

test.skip(process.env.PLAYWRIGHT_SPLIT_RELEASE !== "1", "Requires a split release build");

for (const cold of [true, false]) {
  test(`a failed gameplay download ${cold ? "on a cold visit" : "during navigation"} can recover`, { tag: "@smoke" }, async ({ page, data, isMobileLayout, hasTouch }) => {
    const openAnalysis = async () => {
      const menu = isMobileLayout ? "Open navigation menu" : "Learn";
      await activate(page.getByRole("button", { name: menu, exact: true }), hasTouch);
      await activate(page.getByRole("link", { name: "Analysis", exact: true }), hasTouch);
    };

    let destination = "/analysis";
    if (cold) {
      const { gameId } = await data.game();
      destination = "/game/" + gameId;
    }

    await page.route(gameplayModule, route => route.abort());
    await page.goto(cold ? destination : "/");
    if (!cold) {
      await expectHydrated(page);
      await openAnalysis();
    }

    const recovery = page.getByRole("dialog", { name: "Hive could not load this page." });
    await expect(recovery).toBeVisible();
    await page.unroute(gameplayModule);

    const refreshed = page.waitForEvent("domcontentloaded");
    await activate(recovery.getByRole("button", { name: "Refresh", exact: true }), hasTouch);
    await refreshed;
    await expectHydrated(page);
    if (!cold && new URL(page.url()).pathname === "/") await openAnalysis();
    await expect(page).toHaveURL(url => url.pathname === destination);
    await expect(page.getByTestId("hive-board")).toBeVisible();
  });
}
