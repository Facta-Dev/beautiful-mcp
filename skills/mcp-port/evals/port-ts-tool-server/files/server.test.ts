// server.test.ts — the original test suite the port must carry over.
import { RunsStore, RunRecord, runsGet, runsCancel } from "./server";

function run(id: string, status: RunRecord["status"], updatedAt = 0): RunRecord {
  return { id, name: "run " + id, status, updatedAt };
}

function fakeStore(overrides: Partial<RunsStore> = {}): RunsStore {
  const cancelledIds: string[] = [];
  return {
    list: async (tenantId) => {
      if (tenantId === 2) return [run("b2", "queued")];
      return [run("b1", "running"), run("b2", "succeeded")];
    },
    get: async (tenantId, runId) => {
      if (tenantId === 2 && runId === "b1") return null; // other tenant
      const listed = await (
        overrides.list ?? (async () => [run("b1", "running"), run("b2", "succeeded")])
      )(tenantId);
      return listed.find((r) => r.id === runId) ?? null;
    },
    cancel: async (_tenantId, runId, _actorId) => {
      cancelledIds.push(runId);
      return run(runId, "cancelled");
    },
    ...overrides,
  };
}

import { describe, expect, it } from "vitest";

describe("runsGet", () => {
  it("lists the tenant's runs when no id is given", async () => {
    const out = await runsGet(fakeStore(), 1);
    expect(out.runs.map((r) => r.id)).toEqual(["b1", "b2"]);
  });

  it("fetches one run by id", async () => {
    const out = await runsGet(fakeStore(), 1, "b2");
    expect(out.run.id).toBe("b2");
    expect(out.staleHint).toBe(true); // updatedAt defaults to 0
  });

  it("throws run not found for a missing id", async () => {
    await expect(runsGet(fakeStore(), 1, "zz")).rejects.toThrow("run not found: zz");
  });

  it("cannot see another tenant's run", async () => {
    await expect(runsGet(fakeStore(), 2, "b1")).rejects.toThrow("run not found");
  });
});

describe("runsCancel", () => {
  it("cancels a running run", async () => {
    const out = await runsCancel(fakeStore(), 1, "b1", 7);
    expect(out.run.status).toBe("cancelled");
    expect(out.note).toBe("cancelled");
  });

  it("reports an already-finished run instead of failing", async () => {
    const out = await runsCancel(fakeStore(), 1, "b2", 7);
    expect(out.note).toBe("already finished");
  });

  it("cannot cancel another tenant's run", async () => {
    await expect(runsCancel(fakeStore(), 2, "b1", 7)).rejects.toThrow("run not found");
  });

  it("throws run not found for a missing id", async () => {
    await expect(runsCancel(fakeStore(), 1, "zz", 7)).rejects.toThrow("run not found: zz");
  });
});
