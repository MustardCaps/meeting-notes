import { ClearIconButton } from "./ClearIconButton";

/** The box at the top of a long list that narrows it as you type. The x icon clears it. */
export function ListFilter({
  value,
  onChange,
  placeholder,
}: {
  value: string;
  onChange: (value: string) => void;
  placeholder: string;
}) {
  return (
    <div className="flex w-full max-w-sm items-center gap-1">
      <input
        type="text"
        value={value}
        onChange={(e) => onChange(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Escape") onChange("");
        }}
        placeholder={placeholder}
        aria-label={placeholder}
        className="w-full rounded-md border border-slate-300 bg-white px-2 py-1 text-sm focus:border-slate-500 focus:outline-none"
      />
      {value && <ClearIconButton label="Clear filter" onClick={() => onChange("")} />}
    </div>
  );
}
