import { AssetInfo, TokenMetadata } from './types';

export class RwaTokenClient {
  constructor(
    public readonly contractId: string,
    public readonly rpcUrl: string,
    public readonly networkPassphrase: string
  ) {}

  async name(): Promise<string> {
    return this.simulate('name', []);
  }
  async symbol(): Promise<string> { return this.simulate('symbol', []); }
  async decimals(): Promise<number> { return this.simulate('decimals', []); }
  async balance(id: string): Promise<string> { return this.simulate('balance', [id]); }
  async totalSupply(): Promise<string> { return this.simulate('total_supply', []); }
  async version(): Promise<string> { return this.simulate('version', []); }
  async onchainId(): Promise<string> { return this.simulate('onchain_id', []); }

  // SEP-41 transfers
  async transfer(from: string, to: string, amount: string): Promise<void> {
    return this.invoke('transfer', [from, to, amount]);
  }
  async transferFrom(spender: string, from: string, to: string, amount: string): Promise<void> {
    return this.invoke('transfer_from', [spender, from, to, amount]);
  }
  async approve(from: string, spender: string, amount: string, liveUntilLedger: number): Promise<void> {
    return this.invoke('approve', [from, spender, amount, liveUntilLedger]);
  }
  async allowance(from: string, spender: string): Promise<string> {
    return this.simulate('allowance', [from, spender]);
  }

  // T-REX core
  async mint(to: string, amount: string, operator: string): Promise<void> {
    return this.invoke('mint', [to, amount, operator]);
  }
  async burn(userAddress: string, amount: string, operator: string): Promise<void> {
    return this.invoke('burn', [userAddress, amount, operator]);
  }
  async forcedTransfer(from: string, to: string, amount: string, operator: string): Promise<void> {
    return this.invoke('forced_transfer', [from, to, amount, operator]);
  }
  async recoverBalance(oldAccount: string, newAccount: string, operator: string): Promise<void> {
    return this.invoke('recover_balance', [oldAccount, newAccount, operator]);
  }

  // Freezing
  async setAddressFrozen(userAddress: string, freeze: boolean, operator: string): Promise<void> {
    return this.invoke('set_address_frozen', [userAddress, freeze, operator]);
  }
  async isFrozen(userAddress: string): Promise<boolean> {
    return this.simulate('is_frozen', [userAddress]);
  }
  async freezePartialTokens(userAddress: string, amount: string, operator: string): Promise<void> {
    return this.invoke('freeze_partial_tokens', [userAddress, amount, operator]);
  }
  async unfreezePartialTokens(userAddress: string, amount: string, operator: string): Promise<void> {
    return this.invoke('unfreeze_partial_tokens', [userAddress, amount, operator]);
  }
  async getFrozenTokens(userAddress: string): Promise<string> {
    return this.simulate('get_frozen_tokens', [userAddress]);
  }

  // Compliance & Identity
  async setCompliance(compliance: string, operator: string): Promise<void> {
    return this.invoke('set_compliance', [compliance, operator]);
  }
  /** Returns the compliance contract address, or null if not configured. */
  async getCompliance(): Promise<string | null> {
    return this.simulate('get_compliance', []);
  }
  async setIdentityVerifier(identityVerifier: string, operator: string): Promise<void> {
    return this.invoke('set_identity_verifier', [identityVerifier, operator]);
  }
  /** Returns the identity verifier contract address, or null if not configured. */
  async getIdentityVerifier(): Promise<string | null> {
    return this.simulate('get_identity_verifier', []);
  }
  /** @deprecated Use {@link getIdentityVerifier} instead. */
  async getIdentityVerifierOpt(): Promise<string | null> {
    return this.simulate('get_identity_verifier', []);
  }

  // Pausable
  async pause(caller: string): Promise<void> { return this.invoke('pause', [caller]); }
  async unpause(caller: string): Promise<void> { return this.invoke('unpause', [caller]); }
  async isPaused(): Promise<boolean> { return this.simulate('is_paused_func', []); }

  // Admin & Metadata
  async getAdmin(): Promise<string> { return this.simulate('get_admin', []); }
  async getAssetType(): Promise<string | null> { return this.simulate('get_asset_type', []); }
  async getJurisdiction(): Promise<string | null> { return this.simulate('get_jurisdiction', []); }
  async getAssetClass(): Promise<string | null> { return this.simulate('get_asset_class', []); }
  async getMetadataUri(): Promise<string | null> { return this.simulate('get_metadata_uri', []); }
  async getDividend(): Promise<string | null> { return this.simulate('get_dividend', []); }
  /** @deprecated Use {@link getCompliance} instead. */
  async getComplianceOpt(): Promise<string | null> { return this.simulate('get_compliance', []); }

  async setDividend(admin: string, dividend: string): Promise<void> {
    return this.invoke('set_dividend', [admin, dividend]);
  }
  async setOnchainId(id: string, operator: string): Promise<void> {
    return this.invoke('set_onchain_id', [id, operator]);
  }
  async setMetadata(admin: string, metadata: Partial<TokenMetadata & AssetInfo>): Promise<void> {
    return this.invoke('set_metadata', [
      admin,
      metadata.name || null,
      metadata.symbol || null,
      metadata.decimals != null ? metadata.decimals : null,
      metadata.assetType || null,
      metadata.jurisdiction || null,
      metadata.assetClass || null,
      metadata.metadataUri || null,
    ]);
  }

  // RBAC
  async grantRole(admin: string, user: string, role: string): Promise<void> {
    return this.invoke('grant_role', [admin, user, role]);
  }
  async revokeRole(admin: string, user: string, role: string): Promise<void> {
    return this.invoke('revoke_role', [admin, user, role]);
  }
  async hasRole(user: string, role: string): Promise<boolean> {
    return this.simulate('has_role', [user, role]);
  }

  // Holders
  async holderCount(): Promise<number> { return this.simulate('holder_count', []); }
  async holders(page: number, pageSize: number): Promise<string[]> {
    return this.simulate('holders', [page, pageSize]);
  }

  // Dividend interaction
  async claimDividend(investor: string): Promise<string> {
    return this.invoke('claim_dividend', [investor]);
  }
  async pendingDividend(investor: string): Promise<string> {
    return this.simulate('pending_dividend_func', [investor]);
  }

  private async simulate(method: string, _args: any[]): Promise<any> {
    console.warn(`[RwaTokenClient] Simulating ${method} on ${this.contractId}`);
    return null;
  }

  private async invoke(method: string, _args: any[]): Promise<any> {
    console.warn(`[RwaTokenClient] Invoking ${method} on ${this.contractId}`);
    return null;
  }
}
