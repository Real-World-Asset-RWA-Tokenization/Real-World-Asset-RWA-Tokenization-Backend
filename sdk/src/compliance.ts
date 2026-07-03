export class ComplianceClient {
  constructor(
    public readonly contractId: string,
    public readonly rpcUrl: string,
    public readonly networkPassphrase: string
  ) {}

  async setKycStatus(admin: string, investor: string, status: number): Promise<void> {
    return this.invoke('set_kyc_status', [admin, investor, status]);
  }

  async kycStatus(investor: string): Promise<number> {
    return this.invoke('kyc_status', [investor]);
  }

  async whitelistAdd(admin: string, investor: string): Promise<void> {
    return this.invoke('whitelist_add', [admin, investor]);
  }

  async whitelistRemove(admin: string, investor: string): Promise<void> {
    return this.invoke('whitelist_remove', [admin, investor]);
  }

  async isWhitelisted(investor: string): Promise<boolean> {
    return this.invoke('is_whitelisted', [investor]);
  }

  async blacklistAdd(admin: string, investor: string): Promise<void> {
    return this.invoke('blacklist_add', [admin, investor]);
  }

  async blacklistRemove(admin: string, investor: string): Promise<void> {
    return this.invoke('blacklist_remove', [admin, investor]);
  }

  async isBlacklisted(investor: string): Promise<boolean> {
    return this.invoke('is_blacklisted', [investor]);
  }

  async setTransferLimit(admin: string, investor: string, limit: string): Promise<void> {
    return this.invoke('set_transfer_limit', [admin, investor, limit]);
  }

  async getTransferLimit(investor: string): Promise<string> {
    return this.invoke('get_transfer_limit', [investor]);
  }

  async setDefaultTransferLimit(admin: string, limit: string): Promise<void> {
    return this.invoke('set_default_transfer_limit', [admin, limit]);
  }

  async setAllowedJurisdictions(admin: string, jurisdictions: string[]): Promise<void> {
    return this.invoke('set_allowed_jurisdictions', [admin, jurisdictions]);
  }

  async getAllowedJurisdictions(): Promise<string[]> {
    return this.invoke('get_allowed_jurisdictions', []);
  }

  async setInvestorJurisdiction(admin: string, investor: string, jurisdiction: string): Promise<void> {
    return this.invoke('set_investor_jurisdiction', [admin, investor, jurisdiction]);
  }

  async getInvestorJurisdiction(investor: string): Promise<string | null> {
    return this.invoke('get_investor_jurisdiction', [investor]);
  }

  async setAccredited(admin: string, investor: string, accredited: boolean): Promise<void> {
    return this.invoke('set_accredited', [admin, investor, accredited]);
  }

  async isAccredited(investor: string): Promise<boolean> {
    return this.invoke('is_accredited', [investor]);
  }

  private async invoke(method: string, args: any[]): Promise<any> {
    console.warn(
      `[ComplianceClient] Simulating ${method} call on ${this.contractId}`
    );
    return null;
  }
}
