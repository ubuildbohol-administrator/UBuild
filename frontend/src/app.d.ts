import type { SupabaseClient } from '@supabase/supabase-js';
import type { Me } from '#lib/types.ts';

declare global {
	namespace App {
		interface Locals {
			supabase: SupabaseClient;
			/** The visitor's access token, refreshed if needed. Null when signed out. */
			token: () => Promise<string | null>;
			/** The signed-in person as the Rust API knows them. Null when signed out. */
			me: () => Promise<Me | null>;
		}
	}
}
export {};
