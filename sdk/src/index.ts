import { RwaTokenClient } from './rwa-token';
import { ComplianceClient } from './compliance';
import { InvestorRegistryClient } from './investor-registry';
import { DividendClient } from './dividend';
import { IdentityVerifierClient } from './identity-verifier';

export interface RwaSdkConfig {
  rpcUrl: string;
  networkPassphrase: string;
}

export class RwaTokenizationSDK {
  public readonly rpcUrl: string;
  public readonly networkPassphrase: string;

  constructor(config: RwaSdkConfig) {
    this.rpcUrl = config.rpcUrl;
    this.networkPassphrase = config.networkPassphrase;
  }

  createTokenClient(contractId: string): RwaTokenClient {
    return new RwaTokenClient(contractId, this.rpcUrl, this.networkPassphrase);
  }

  createComplianceClient(contractId: string): ComplianceClient {
    return new ComplianceClient(contractId, this.rpcUrl, this.networkPassphrase);
  }

  createInvestorRegistryClient(contractId: string): InvestorRegistryClient {
    return new InvestorRegistryClient(contractId, this.rpcUrl, this.networkPassphrase);
  }

  createDividendClient(contractId: string): DividendClient {
    return new DividendClient(contractId, this.rpcUrl, this.networkPassphrase);
  }

  createIdentityVerifierClient(contractId: string): IdentityVerifierClient {
    return new IdentityVerifierClient(contractId, this.rpcUrl, this.networkPassphrase);
  }
}

export {
  RwaTokenClient,
  ComplianceClient,
  InvestorRegistryClient,
  DividendClient,
  IdentityVerifierClient,
};

export * from './types';
