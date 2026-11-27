import { describe, expect, it } from "vitest";
import { reviewSentence, toSend, validProjectKey } from "./send";
import type { SendReview } from "../types/send";

const review = (sent: (string | null)[]): SendReview => ({
  destination: "project ABC, issue type Task",
  account: null,
  items: sent.map((alreadySent, i) => ({
    taskId: `t${i}`,
    content: { title: `Task ${i}`, notes: "", due: null },
    alreadySent,
  })),
});

describe("send review", () => {
  it("skips tasks that were sent before", () => {
    expect(toSend(review([null, "ABC-1", null]))).toEqual(["t0", "t2"]);
  });

  it("says how many will be created and where", () => {
    expect(reviewSentence("jira", review([null, "ABC-1"]))).toMatch(
      /^Continue creates 1 Jira issue in project ABC, issue type Task with .*exactly.*Claude Code/,
    );
    expect(
      reviewSentence("reminders", { ...review([null, null]), destination: "your default list" }),
    ).toBe(
      "Continue adds 2 reminders to your default list in Apple Reminders on this Mac. No AI is used.",
    );
    expect(reviewSentence("jira", review(["ABC-1"]))).toBe(
      "Every task here was sent before. Nothing will be sent.",
    );
  });

  it("checks project keys like the backend", () => {
    expect(validProjectKey("ABC")).toBe(true);
    expect(validProjectKey("OPS_2")).toBe(true);
    expect(validProjectKey("abc")).toBe(false);
    expect(validProjectKey("")).toBe(false);
  });
});
