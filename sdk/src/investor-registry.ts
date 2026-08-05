import { InvestorInfo } from './types';

export class InvestorRegistryClient {
  constructor(
    public readonly contractId: string,
    public readonly rpcUrl: string,
    public readonly networkPassphrase: string
  ) {}

  async register(
    admin: string,
    investor: string,
    jurisdiction: string,
    accredited: boolean,
    metadataUri?: string
  ): Promise<void> {
    return this.invoke('register', [
      admin,
      investor,
      jurisdiction,
      accredited,
      metadataUri || null,
    ]);
  }

  async updateKyc(
    admin: string,
    investor: string,
    kycStatus: number,
    providerRef: string
  ): Promise<void> {
    return this.invoke('update_kyc', [admin, investor, kycStatus, providerRef]);
  }

  async updateInvestor(
    admin: string,
    investor: string,
    jurisdiction?: string,
    accredited?: boolean,
    metadataUri?: string
  ): Promise<void> {
    return this.invoke('update_investor', [
      admin,
      investor,
      jurisdiction || null,
      accredited != null ? accredited : null,
      metadataUri || null,
    ]);
  }

  async getInvestor(investor: string): Promise<InvestorInfo | null> {
    return this.simulate('get_investor', [investor]);
  }

  async isInvestor(investor: string): Promise<boolean> {
    return this.simulate('is_investor', [investor]);
  }

  async getInvestorCount(): Promise<number> {
    return this.simulate('get_investor_count', []);
  }

  async isKycApproved(investor: string): Promise<boolean> {
    return this.simulate('is_kyc_approved', [investor]);
  }

  async getAdmin(): Promise<string> {
    return this.simulate('get_admin', []);
  }

  async transferAdmin(admin: string, newAdmin: string): Promise<void> {
    return this.invoke('transfer_admin', [admin, newAdmin]);
  }

  private async simulate(method: string, _args: any[]): Promise<any> {
    console.warn(`[InvestorRegistryClient] Simulating ${method} on ${this.contractId}`);
    return null;
  }
  private async invoke(method: string, _args: any[]): Promise<any> {
    console.warn(
      `[InvestorRegistryClient] Invoking ${method} call on ${this.contractId}`
    );
    return null;
  }
}
