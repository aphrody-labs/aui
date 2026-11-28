/**
 * Real @base-ui/react 1.9.0 + Tailwind CSS v4 + shadcn CVA + tailwind-merge components.
 * Zero homemade primitives — wraps real Base UI directly with zero-slop semantic token classes.
 */

import * as BaseUi from "@base-ui/react";
import { cva, type VariantProps } from "class-variance-authority";
import { type ClassValue, clsx } from "clsx";
import type * as React from "react";
import { twMerge } from "tailwind-merge";

// Re-export the complete upstream @base-ui/react primitive suite
export { BaseUi };

export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}

export const auiButtonVariants = cva(
  "inline-flex items-center justify-center rounded-md font-medium transition-colors focus-visible:outline-2 focus-visible:outline-primary disabled:pointer-events-none disabled:opacity-50",
  {
    variants: {
      variant: {
        default: "bg-surface text-foreground border border-border hover:bg-elevated",
        primary: "bg-primary text-foreground border border-transparent",
        destructive: "bg-destructive text-foreground border border-transparent",
        outline: "bg-transparent text-foreground border border-border hover:bg-elevated",
        ghost: "bg-transparent text-foreground hover:bg-elevated",
      },
      size: {
        sm: "h-8 px-3 text-xs",
        md: "h-9 px-4 text-sm",
        lg: "h-11 px-5 text-base",
      },
    },
    defaultVariants: {
      variant: "default",
      size: "md",
    },
  },
);

export interface AuiButtonProps
  extends React.ComponentProps<typeof BaseUi.Button>,
    VariantProps<typeof auiButtonVariants> {}

export function AuiButton({ className, variant, size, ...props }: AuiButtonProps): React.JSX.Element {
  return (
    <BaseUi.Button
      data-slot="button"
      className={cn(auiButtonVariants({ variant, size }), className)}
      {...props}
    />
  );
}

export interface AuiSurfaceProps extends React.HTMLAttributes<HTMLElement> {
  elevated?: boolean;
}

export function AuiSurface({ className, elevated = false, ...props }: AuiSurfaceProps): React.JSX.Element {
  return (
    <section
      data-slot="surface"
      className={cn(
        "rounded-md border border-border text-foreground p-5",
        elevated ? "bg-elevated" : "bg-surface",
        className,
      )}
      {...props}
    />
  );
}

export const AuiDialog = BaseUi.Dialog;
export const AuiTabs = BaseUi.Tabs;
export const AuiSelect = BaseUi.Select;
export const AuiPopover = BaseUi.Popover;
export const AuiMenu = BaseUi.Menu;
export const AuiSwitch = BaseUi.Switch;
export const AuiSlider = BaseUi.Slider;
export const AuiTooltip = BaseUi.Tooltip;
export const AuiAccordion = BaseUi.Accordion;
export const AuiInput = BaseUi.Input;
