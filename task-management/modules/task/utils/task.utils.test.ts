import assert from "node:assert/strict";
import { describe, it } from "node:test";
import {
  MAX_TASK_TITLE_LENGTH,
  formatPriorityLabel,
  formatStatusLabel,
  toggleTaskSelection,
  validateTaskTitle,
} from "./task.utils.ts";

describe("modules/task/utils", () => {
  it("validates task title length after trimming", () => {
    assert.equal(
      validateTaskTitle(""),
      "Title must be between 1 and 200 characters.",
    );
    assert.equal(
      validateTaskTitle("   "),
      "Title must be between 1 and 200 characters.",
    );
    assert.equal(validateTaskTitle("Ship auth slice"), null);
    assert.equal(
      validateTaskTitle("a".repeat(MAX_TASK_TITLE_LENGTH)),
      null,
    );
    assert.equal(
      validateTaskTitle("a".repeat(MAX_TASK_TITLE_LENGTH + 1)),
      "Title must be between 1 and 200 characters.",
    );
  });

  it("toggles task IDs cleanly without mutating the source array", () => {
    const initial = ["task-1", "task-2"];
    const added = toggleTaskSelection(initial, "task-3");
    assert.deepEqual(added, ["task-1", "task-2", "task-3"]);
    assert.deepEqual(initial, ["task-1", "task-2"]);

    const removed = toggleTaskSelection(added, "task-2");
    assert.deepEqual(removed, ["task-1", "task-3"]);
  });

  it("formats task priority and status labels", () => {
    assert.equal(formatPriorityLabel("high"), "High");
    assert.equal(formatPriorityLabel("medium"), "Medium");
    assert.equal(formatPriorityLabel("low"), "Low");

    assert.equal(formatStatusLabel("todo"), "To Do");
    assert.equal(formatStatusLabel("in_progress"), "In Progress");
    assert.equal(formatStatusLabel("done"), "Done");
  });
});
