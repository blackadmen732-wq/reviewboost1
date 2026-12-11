import type { Metadata } from "next";
import { ArrowLeft } from "lucide-react";
import Link from "next/link";

import { AppShell } from "@/features/dashboard/app-shell";
import { BillingPanel } from "@/features/dashboard/billing-panel";
import { readOwnerBilling, requireOwner } from "@/lib/server/owner-data";

export const metadata: Metadata = {
  title: "Billing — ReviewBoost",
  robots: { index: false, follow: false },
};

export const dynamic = "force-dynamic";

/**
 * Billing.
 *
 * Every value on this page comes from the backend. Nothing here writes
 * "Starter", "trialing", "150", "7 days remaining", a next invoice date, or a
 * card — because a page that fills those in when the data is missing is a page
 * that tells a business it is subscribed when it is not.
 */
export default async function BillingPage() {
  const { organization } = await requireOwner("/settings/billing");
  const billing = await readOwnerBilling(organization.orgId);

  return (
    <AppShell businessName={organization.name}>
      <div className="mb-6">
        <Link
          href="/settings#account-heading"
          className="mb-2 inline-flex min-h-11 items-center gap-2 rounded-[var(--radius-control)] px-2 text-sm font-medium text-muted hover:text-ink focus-visible:outline-none focus-visible:ring-4 focus-visible:ring-[color:var(--rb-focus-soft)]"
        >
          <ArrowLeft className="size-4" aria-hidden="true" />
          Back to account settings
        </Link>
        <h1 className="text-2xl font-semibold tracking-[-0.02em] text-ink">Billing</h1>
        <p className="mt-1 text-base text-muted">Your plan, and what it includes.</p>
      </div>

      <BillingPanel billing={billing} />
    </AppShell>
  );
}
