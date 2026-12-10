import * as SliderPrimitive from "@radix-ui/react-slider";

import { cn } from "../../lib/utils";

interface SliderProps {
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  disabled?: boolean;
  onChange: (value: number) => void;
}

/** A labelled single-value slider. */
export function Slider({ label, value, min, max, step = 1, disabled = false, onChange }: SliderProps) {
  return (
    <div className={cn("flex flex-col gap-1.5 transition-opacity duration-150", disabled && "opacity-45")}>
      <span className="text-xs text-muted-foreground">{label}</span>
      <SliderPrimitive.Root
        className="relative flex h-4 w-full touch-none items-center"
        value={[value]}
        min={min}
        max={max}
        step={step}
        disabled={disabled}
        onValueChange={(values) => {
          const next = values[0];
          if (next !== undefined) {
            onChange(next);
          }
        }}
      >
        <SliderPrimitive.Track className="relative h-1 grow overflow-hidden rounded-full bg-secondary">
          <SliderPrimitive.Range className="absolute h-full bg-primary" />
        </SliderPrimitive.Track>
        <SliderPrimitive.Thumb
          aria-label={label}
          className="block size-3.5 rounded-full border border-primary bg-background shadow outline-none transition-[box-shadow,transform] duration-150 hover:scale-110 focus-visible:ring-4 focus-visible:ring-ring/30"
        />
      </SliderPrimitive.Root>
    </div>
  );
}
