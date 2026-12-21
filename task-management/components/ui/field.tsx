"use client"

import * as React from "react"
import { Slot } from "radix-ui"

import { cn } from "@/lib/utils"
import { Label } from "@/components/ui/label"

export interface FieldProps {
  /** Visible label. Required: a placeholder is not a label. */
  label: React.ReactNode
  /** Help text shown under the control and linked with aria-describedby. */
  description?: React.ReactNode
  /** Error text. Sets aria-invalid on the control, links the message, and announces it. */
  error?: React.ReactNode
  /** Marks the control required for assistive tech and shows a visual marker. */
  required?: boolean
  /** Override the generated id. */
  id?: string
  className?: string
  /** Exactly one form control: <Input>, <Textarea>, <SelectTrigger>, <Checkbox>, … */
  children: React.ReactElement
}

/**
 * One form row: label + control + help text + error, wired together.
 *
 *   <Field label="Email" error={errors.email}>
 *     <Input type="email" name="email" autoComplete="email" />
 *   </Field>
 *
 * The child automatically gets `id`, `aria-describedby`, `aria-invalid` and
 * `aria-required`, so clicking the label focuses it and screen readers read the
 * error. Don't hand-write these attributes.
 */
export function Field({ label, description, error, required, id, className, children }: FieldProps) {
  const autoId = React.useId()
  const controlId = id ?? `field-${autoId}`
  const descriptionId = description ? `${controlId}-description` : undefined
  const errorId = error ? `${controlId}-error` : undefined
  const describedBy = [descriptionId, errorId].filter(Boolean).join(" ") || undefined

  return (
    <div data-slot="field" data-invalid={error ? true : undefined} className={cn("grid gap-2", className)}>
      <Label htmlFor={controlId}>
        {label}
        {required && (
          <span className="text-destructive" aria-hidden="true">
            *
          </span>
        )}
      </Label>
      <Slot.Root
        id={controlId}
        aria-describedby={describedBy}
        aria-invalid={error ? true : undefined}
        aria-required={required || undefined}
      >
        {children}
      </Slot.Root>
      {description && (
        <p id={descriptionId} className="text-sm text-muted-foreground">
          {description}
        </p>
      )}
      {/* Live region stays mounted so new errors are announced, not just rendered. */}
      <p id={errorId} aria-live="polite" className={cn("text-sm text-destructive", !error && "sr-only")}>
        {error}
      </p>
    </div>
  )
}
