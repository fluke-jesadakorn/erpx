import "server-only";
import contract from "./ecommerce-read-tail-r32-sources.json" with { type: "json" };

/** Native-owned Ecommerce read-tail r32 statement contract. The attachment
 * owner listing version step was the last SQL statement literal left in this
 * TypeScript owner. The exact text lives in the owner JSON contract, bound into
 * Rust with `include_str!`; the target is a closed discriminator, never caller
 * supplied SQL or a relation name. */
const step = contract as { readonly ecommerceListingVersionStep: string };

export const ecommerceAttachmentVersionStep = (targetType: string): string | null =>
  targetType === "ecommerce_listing" ? step.ecommerceListingVersionStep : null;
