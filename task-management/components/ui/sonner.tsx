"use client"

import type * as React from "react"
import { Toaster as Sonner, toast, type ToasterProps } from "sonner"

/**
 * Mount <Toaster /> ONCE at the app root, then call `toast(...)` anywhere.
 * Toasts are announced to screen readers, pause on hover, stack, and can be
 * dismissed. Never use window.alert(), and never build a toast from a fixed div
 * and setTimeout.
 *
 * Rule of thumb: toast for "it worked" and for errors the user can't fix in
 * place; inline <Field error> for validation; <ConfirmDialog> before destructive
 * actions (or a toast with an Undo action).
 */
export function Toaster(props: ToasterProps) {
  return (
    <Sonner
      className="toaster group"
      closeButton
      richColors
      style={
        {
          "--normal-bg": "var(--popover)",
          "--normal-text": "var(--popover-foreground)",
          "--normal-border": "var(--border)",
          zIndex: "var(--z-toast)",
        } as React.CSSProperties
      }
      {...props}
    />
  )
}

export { toast }
