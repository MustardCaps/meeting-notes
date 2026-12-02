import { describe, expect, it } from "vitest";
import { matchesProject, taskProjectId } from "./taskProject";

const meetings = [
  { id: "m1", projectId: "p1" },
  { id: "m2", projectId: null },
];
const inProject = { meetingId: "m1" };
const meetingNoProject = { meetingId: "m2" };
const noMeeting = { meetingId: null };

describe("taskProjectId", () => {
  it("is the project of the task's meeting", () => {
    expect(taskProjectId(inProject, meetings)).toBe("p1");
    expect(taskProjectId(meetingNoProject, meetings)).toBeNull();
    expect(taskProjectId(noMeeting, meetings)).toBeNull();
    expect(taskProjectId({ meetingId: "gone" }, meetings)).toBeNull();
  });
});

describe("matchesProject", () => {
  it("keeps every task for all projects", () => {
    expect(matchesProject(noMeeting, meetings, "all")).toBe(true);
  });

  it("keeps tasks without a project for no project", () => {
    expect(matchesProject(noMeeting, meetings, "none")).toBe(true);
    expect(matchesProject(meetingNoProject, meetings, "none")).toBe(true);
    expect(matchesProject(inProject, meetings, "none")).toBe(false);
  });

  it("keeps tasks in the chosen project", () => {
    expect(matchesProject(inProject, meetings, "p1")).toBe(true);
    expect(matchesProject(inProject, meetings, "p2")).toBe(false);
    expect(matchesProject(noMeeting, meetings, "p1")).toBe(false);
  });
});
