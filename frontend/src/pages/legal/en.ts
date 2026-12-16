import type { LegalSet } from "./types";

// Values in [brackets] must be filled in by the operator. Have these reviewed by counsel before publishing.
export const en: LegalSet = {
  privacy: {
    title: "Privacy Policy",
    updated: "Effective: [effective date]",
    intro: "[Company name] (\"we\") processes personal information of users of crayon.email (the \"Service\") in accordance with applicable law, including the Korean Personal Information Protection Act. This policy explains what we process and why, how long we keep it, and the rights you have.",
    sections: [
      {
        heading: "1. Information we process",
        items: [
          "Account: sign-in ID (email address), password (stored only as a one-way hash), display name",
          "Domains: the domain names you register and the DNS record details needed to connect them",
          "Mail: headers, bodies and attachments of mail you send and receive, plus contacts, labels and other content you store",
          "Forwarding: the external addresses you forward mail to and whether they are confirmed",
          "Access logs: IP address, time of access, browser information, successful and failed sign-ins",
          "If you use single sign-on (SSO): the email address and identifier your sign-in provider sends us",
        ],
      },
      {
        heading: "2. Why we process it",
        items: [
          "Creating your account, verifying you and managing the account",
          "Providing the Service: receiving, sending, storing and forwarding mail",
          "Blocking spam and malicious mail, preventing abuse and responding to security incidents",
          "Answering your questions and sending service notices",
        ],
      },
      {
        heading: "3. How long we keep it",
        paragraphs: [
          "We delete personal information without delay once its purpose is fulfilled. When you delete your account, your account data and stored mail are deleted within [period].",
          "Access logs are kept for three months as required by the Korean Protection of Communications Secrets Act, or longer where another law requires it.",
        ],
      },
      {
        heading: "4. Sharing with third parties",
        paragraphs: [
          "We do not share personal information with third parties except with your consent or where the law requires it. If you turn on forwarding, incoming mail is sent to the external address you confirmed.",
        ],
      },
      {
        heading: "5. Service providers",
        items: [
          "[Hosting provider]: server operation and data storage",
          "Cloudflare, Inc.: management of your domain's DNS records if you use \"Hand over DNS\"",
          "[Payment processor]: payment processing for paid plans (if paid plans are offered)",
        ],
      },
      {
        heading: "6. International transfers",
        paragraphs: [
          "Where a provider is located outside Korea, the data transferred, destination country, timing and method of transfer, and retention period are listed here. [International transfer details]",
        ],
      },
      {
        heading: "7. Deletion",
        paragraphs: [
          "Personal information whose retention period has ended is deleted in a way that cannot be recovered. Copies in backups are deleted when the backup retention period ends.",
        ],
      },
      {
        heading: "8. Your rights",
        paragraphs: [
          "You may access, correct or delete your personal information, or ask us to stop processing it, at any time. Do it yourself in Settings or contact us below and we will act without delay.",
        ],
      },
      {
        heading: "9. Security measures",
        paragraphs: [
          "Our safeguards, including hashed passwords, encrypted connections, access control and access logging, are described on the Security page.",
        ],
      },
      {
        heading: "10. Cookies",
        paragraphs: [
          "The Service uses only a session cookie to keep you signed in. We do not use advertising or tracking cookies. If you block cookies in your browser, you will not be able to sign in.",
        ],
      },
      {
        heading: "11. Privacy officer",
        items: [
          "Officer: [name], [title]",
          "Contact: support@crayon.email",
        ],
        paragraphs: [
          "You can also contact the Korean Personal Information Infringement Report Center (118) or the Personal Information Dispute Mediation Committee (1833-6972).",
        ],
      },
      {
        heading: "12. Changes to this policy",
        paragraphs: [
          "We announce changes in the Service at least 7 days before they take effect, and at least 30 days before for changes that materially affect your rights.",
        ],
      },
    ],
  },
  terms: {
    title: "Terms of Service",
    updated: "Effective: [effective date]",
    intro: "These terms set out the conditions for using crayon.email (the \"Service\") provided by [Company name] (\"we\"), and the rights and obligations of you and us.",
    sections: [
      {
        heading: "1. The Service",
        paragraphs: [
          "The Service lets you receive, send, store and forward mail on domains you own or are authorized to manage.",
        ],
      },
      {
        heading: "2. Accounts",
        items: [
          "Sign up with accurate information and keep your account and password safe.",
          "If you learn that your account has been compromised, change your password immediately and tell us.",
          "You must be at least 14 years old to sign up.",
        ],
      },
      {
        heading: "3. Domains",
        items: [
          "You must own or be authorized to manage each domain you register. We verify ownership with a DNS record.",
          "You are responsible for keeping your domain registration current. Mail cannot be received if the domain expires.",
        ],
      },
      {
        heading: "4. Prohibited use",
        items: [
          "Sending unsolicited bulk or commercial mail (spam)",
          "Phishing, distributing malware or impersonating others",
          "Using someone else's domain or account without permission",
          "Disrupting the Service or circumventing its security measures",
          "Breaking the law or infringing the rights of others",
        ],
      },
      {
        heading: "5. Suspension",
        paragraphs: [
          "If you break section 4, we may block sending or suspend your account. Except in urgent cases, we will tell you first and give you a chance to respond.",
        ],
      },
      {
        heading: "6. Fees",
        paragraphs: [
          "Free and paid plans and their prices are shown in the Service. Payment, cancellation and refunds for paid plans follow the [refund policy].",
        ],
      },
      {
        heading: "7. Changes and interruptions",
        paragraphs: [
          "We may change the Service when needed for operation and will announce changes that disadvantage you in advance. The Service may be interrupted temporarily for maintenance, outages or events beyond our control.",
        ],
      },
      {
        heading: "8. Limitation of liability",
        paragraphs: [
          "We work to handle mail reliably, but we are not liable for losses caused by things outside our control, such as rejection by the receiving server, errors in your DNS settings or an expired domain. We recommend keeping your own copies of important mail.",
        ],
      },
      {
        heading: "9. Termination",
        paragraphs: [
          "You can end this agreement at any time by deleting your account in Settings. Deleted mail and data cannot be recovered.",
        ],
      },
      {
        heading: "10. Changes to these terms",
        paragraphs: [
          "We announce changes in the Service at least 7 days before they take effect (30 days for changes that disadvantage you). If you do not agree, you may stop using the Service and close your account.",
        ],
      },
      {
        heading: "11. Governing law",
        paragraphs: [
          "These terms are governed by the laws of the Republic of Korea, and disputes are subject to the jurisdiction of [court].",
        ],
      },
    ],
  },
  security: {
    title: "Security",
    updated: "Last updated: [date]",
    intro: "How crayon.email protects your account and your mail. If you find a security issue, please contact us using the address at the bottom of this page.",
    sections: [
      {
        heading: "Account protection",
        items: [
          "Passwords are hashed with Argon2. We never store the original password.",
          "Session cookies are Secure, HttpOnly and SameSite=Strict, so scripts on other sites cannot read or send them.",
          "Sign-up and sign-in attempts are rate limited to stop brute-force attacks.",
          "Organizations can enforce their own sign-in policy through OIDC single sign-on (SSO).",
        ],
      },
      {
        heading: "Encryption in transit",
        items: [
          "The web app and API are served over HTTPS only.",
          "Mail apps connect over implicit TLS (IMAP 993, SMTP 465).",
          "The web app applies a strict Content Security Policy and runs no third-party scripts.",
        ],
      },
      {
        heading: "Mail authentication",
        items: [
          "Outgoing mail carries two DKIM signatures, RSA and Ed25519, so receivers can detect forgery.",
          "We guide you through SPF and DMARC to make it harder for others to spoof your domain.",
          "A domain is connected only after ownership is verified with a DNS TXT record.",
        ],
      },
      {
        heading: "Incoming mail and forwarding",
        items: [
          "Incoming mail is checked for spam, and mail judged to be spam is not forwarded.",
          "Mail is forwarded only to addresses you approved through a confirmation message.",
        ],
      },
      {
        heading: "Operations",
        items: [
          "Administrative actions are recorded in an audit log.",
          "Data is backed up regularly. [Backup frequency and retention]",
        ],
      },
      {
        heading: "Reporting vulnerabilities",
        paragraphs: [
          "If you find a vulnerability, please tell us at support@crayon.email before disclosing it publicly, with steps to reproduce. We will not take legal action against good-faith reports.",
        ],
      },
    ],
  },
};
