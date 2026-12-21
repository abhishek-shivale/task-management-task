"use client";

import * as React from "react";
import { PlusIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Field } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import type { TaskPriority } from "@/types";
import type { CreateTaskFormProps } from "../types";
import { validateTaskTitle } from "../utils/task.utils";

export function CreateTaskForm({ isCreating, onCreate }: CreateTaskFormProps) {
  const [title, setTitle] = React.useState("");
  const [description, setDescription] = React.useState("");
  const [priority, setPriority] = React.useState<TaskPriority>("medium");
  const [titleError, setTitleError] = React.useState<string | null>(null);

  const handleSubmit = async (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const validationError = validateTaskTitle(title);
    setTitleError(validationError);
    if (validationError) return;

    const trimmedDescription = description.trim();
    const created = await onCreate({
      title: title.trim(),
      description: trimmedDescription || undefined,
      priority,
    });

    if (created) {
      setTitle("");
      setDescription("");
      setPriority("medium");
      setTitleError(null);
    }
  };

  return (
    <section
      aria-labelledby="create-task-heading"
      className="rounded-xl border bg-card p-6 text-card-foreground shadow-xs"
    >
      <div className="space-y-1">
        <h2
          id="create-task-heading"
          className="text-lg font-semibold tracking-tight"
        >
          Create task
        </h2>
        <p className="text-sm text-muted-foreground">
          Calls{" "}
          <code className="rounded bg-muted px-1.5 py-0.5 font-mono text-xs">
            POST /tasks
          </code>{" "}
          with your Admin JWT.
        </p>
      </div>

      <form
        onSubmit={(event) => void handleSubmit(event)}
        className="mt-5 space-y-4"
        noValidate
      >
        <div className="grid gap-4 sm:grid-cols-[1fr_180px]">
          <Field label="Title" error={titleError} required>
            <Input
              type="text"
              name="title"
              value={title}
              onChange={(event) => {
                setTitle(event.target.value);
                if (titleError) setTitleError(null);
              }}
              disabled={isCreating}
            />
          </Field>

          <Field label="Priority">
            <Select
              value={priority}
              onValueChange={(value) => setPriority(value as TaskPriority)}
              disabled={isCreating}
            >
              <SelectTrigger className="w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="low">Low</SelectItem>
                <SelectItem value="medium">Medium</SelectItem>
                <SelectItem value="high">High</SelectItem>
              </SelectContent>
            </Select>
          </Field>
        </div>

        <Field
          label="Description (optional)"
          description="Add concise context or acceptance criteria."
        >
          <Textarea
            name="description"
            value={description}
            onChange={(event) => setDescription(event.target.value)}
            disabled={isCreating}
            rows={2}
          />
        </Field>

        <Button type="submit" loading={isCreating}>
          <PlusIcon aria-hidden="true" />
          Create Task
        </Button>
      </form>
    </section>
  );
}
