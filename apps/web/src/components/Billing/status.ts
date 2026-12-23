import type { BillResponse, PaymentMethod } from "@neighborhood/contracts";
import type { Tone } from "@web/components/Lists/Pill";

export const METHODS: Record<PaymentMethod, string> = {
  upi: "UPI",
  bank: "Bank Transfer",
  cash: "Cash",
  cheque: "Cheque",
  other: "Other",
};

export function billState({ status }: BillResponse): { label: string; tone: Tone } {
  switch (status) {
    case "due":
      return { label: "Not Paid", tone: "waiting" };
    case "overdue":
      return { label: "Overdue", tone: "bad" };
    case "paid":
      return { label: "Paid", tone: "good" };
    case "void":
      return { label: "Withdrawn", tone: "plain" };
  }
}
