import type { ReactNode } from "react";
import { Breadcrumb, type Crumb } from "./Breadcrumb";

/**
 * Two columns on a wide window: the item on the left, its related panel on the right.
 * On a narrow window the panel moves below the item. The breadcrumb path sits above the item.
 */
export function DetailLayout({
  children,
  related,
  crumbs,
}: {
  children: ReactNode;
  related: ReactNode;
  crumbs?: Crumb[];
}) {
  return (
    <div className="mx-auto grid w-full max-w-7xl gap-8 p-6 lg:grid-cols-[minmax(0,1fr)_320px]">
      <div className="flex min-w-0 flex-col gap-8">
        {crumbs && <Breadcrumb items={crumbs} />}
        {children}
      </div>
      <aside className="flex min-w-0 flex-col gap-4 lg:sticky lg:top-6 lg:self-start">
        {related}
      </aside>
    </div>
  );
}
