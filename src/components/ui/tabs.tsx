import * as TabsPrimitive from "@radix-ui/react-tabs";

import { cn } from "../../lib/utils";

interface SegmentedTabsProps<Value extends string> {
  label: string;
  value: Value;
  options: ReadonlyArray<{ value: Value; label: string }>;
  onChange: (value: Value) => void;
  className?: string;
}

/** A row of mutually exclusive choices, styled as a segmented control. */
export function SegmentedTabs<Value extends string>({
  label,
  value,
  options,
  onChange,
  className,
}: SegmentedTabsProps<Value>) {
  return (
    <TabsPrimitive.Root value={value} onValueChange={(next) => onChange(next as Value)}>
      <TabsPrimitive.List
        aria-label={label}
        className={cn("flex w-full gap-0.5 rounded-lg bg-muted p-0.5", className)}
      >
        {options.map((option) => (
          <TabsPrimitive.Trigger
            key={option.value}
            value={option.value}
            className="h-6.5 min-w-0 flex-1 truncate rounded-md px-1.5 text-xs font-medium text-muted-foreground outline-none transition-[background-color,color,box-shadow] duration-150 ease-out hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring/60 data-[state=active]:bg-background data-[state=active]:text-foreground data-[state=active]:shadow-sm"
          >
            {option.label}
          </TabsPrimitive.Trigger>
        ))}
      </TabsPrimitive.List>
    </TabsPrimitive.Root>
  );
}
