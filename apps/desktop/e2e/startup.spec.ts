import { networkInterfaces } from "node:os";
import { connect } from "node:net";
import AxeBuilder from "@axe-core/playwright";
import { test, expect } from "@playwright/test";

test("the development server is not reachable from the network", async () => {
  const addresses = Object.values(networkInterfaces())
    .flat()
    .filter((entry) => entry && !entry.internal && entry.family === "IPv4")
    .map((entry) => entry!.address);
  const reachable = await Promise.all(
    addresses.map(
      (host) =>
        new Promise<boolean>((resolve) => {
          const socket = connect({ host, port: 1420, timeout: 2000 });
          const finish = (open: boolean) => {
            socket.destroy();
            resolve(open);
          };
          socket.once("connect", () => finish(true));
          socket.once("error", () => finish(false));
          socket.once("timeout", () => finish(false));
        }),
    ),
  );
  expect(addresses.filter((_, index) => reachable[index])).toEqual([]);
});

test("a busy port can be changed from the startup screen", async ({ page }) => {
  await page.addInitScript(() => {
    let chosen: number | undefined;
    Object.defineProperty(window, "__TAURI_EVENT_PLUGIN_INTERNALS__", { value: { unregisterListener: () => {} } });
    Object.defineProperty(window, "__TAURI_INTERNALS__", { value: {
      metadata: { currentWebview: { label: "main" }, currentWindow: { label: "main" } },
      transformCallback: () => 1,
      unregisterCallback: () => {},
      invoke: async (command: string, args: { port?: number }) => {
        if (command === "snapshot")
          throw chosen ? "Starting securely." : "TCP port 24810 is already in use or reserved on this computer.";
        if (command === "busy_port") return chosen ? null : 24810;
        if (command === "start_on_port") {
          chosen = args.port;
          document.documentElement.dataset.port = String(chosen);
          return;
        }
        return 1;
      },
    } });
  });
  await page.goto("/");
  await expect(page.getByRole("alert")).toContainText("24810 is already in use");
  const port = page.getByLabel("Port for this computer");
  await expect(port).toHaveValue("24810");
  await port.fill("80");
  // The one-second status poll must not discard what is being typed.
  await page.waitForTimeout(1300);
  await expect(port).toHaveValue("80");
  await page.getByRole("button", { name: "Start with this port" }).click();
  await expect(page.getByText("Enter a port from 1025 to 65535.")).toBeVisible();
  await expect(page.locator("html")).not.toHaveAttribute("data-port", /.*/);
  const results = await new AxeBuilder({ page }).analyze();
  expect(results.violations).toEqual([]);
  await port.fill("24811");
  await page.getByRole("button", { name: "Start with this port" }).click();
  await expect(page.locator("html")).toHaveAttribute("data-port", "24811");
  await expect(port).toHaveCount(0);
  await expect(page.getByText("Starting securely.")).toBeVisible();
});

test("protected startup keeps native chrome available without sample data", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.addInitScript(() => {
    Object.defineProperty(window, "__TAURI_EVENT_PLUGIN_INTERNALS__", { value: { unregisterListener: () => {} } });
    Object.defineProperty(window, "__TAURI_INTERNALS__", { value: {
      metadata: { currentWebview: { label: "main" }, currentWindow: { label: "main" } },
      transformCallback: () => 1,
      unregisterCallback: () => {},
      invoke: async (command: string) => {
        if (command === "busy_port") return null;
        if (command === "snapshot") throw "Waiting for protected pairing identity approval";
        if (command === "quit_app") {
          document.documentElement.dataset.quitRequested = "true";
          return;
        }
        return 1;
      },
    } });
  });
  await page.goto("/");
  await expect(page.getByText("Waiting for protected pairing identity approval")).toBeVisible();
  await expect(page.getByText("Studio Mac")).toHaveCount(0);
  await expect(page.getByText("Design PC")).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Pause", exact: true })).toHaveCount(0);
  await page.getByRole("button", { name: "Check again" }).click();
  await page.getByRole("button", { name: "Quit application" }).click();
  await expect(page.locator("html")).toHaveAttribute("data-quit-requested", "true");
  expect(errors).toEqual([]);
});
