# API inventory

Every API the developer portal at <https://developers.cchaxcess.com> serves to a signed-in
developer, and every operation it publishes for each, as exported on 2026-12-18. This file
is generated from the catalog the CLI embeds: regenerate it with `scripts/inventory.py`
after editing `catalog/`.

**64 APIs, 1363 operations.** Each row is callable as
`cch-practice-cli <api> <operation>`.

- **Listed (32):** shown on the portal's APIs page,
  <https://developers.cchaxcess.com/apis>.
- **Unlisted (32):** returned by the portal's backend but not shown on that
  page. They include internal and demo services, so some will refuse calls from a firm's
  integrator key.

| # | API | CLI name | Listed | Type | Gateway path | Operations |
| ---: | --- | --- | --- | --- | --- | ---: |
| 1 | Audit Engagement API v1 | `audit-engagement-v1` | yes | graphql | `/audit/engagement` | 0 |
| 2 | Audit Engagement API v2 | `audit-engagement-v2` | yes | graphql | `/audit/engagement` | 0 |
| 3 | Authentication Login | `auth-login` | yes | http | `/api/AuthService` | 3 |
| 4 | Authentication Session and Password | `auth-session` | yes | http | `/api/SessionService` | 3 |
| 5 | Client | `client` | yes | http | `/api/ClientService` | 42 |
| 6 | Client Associate | `client-associate` | yes | http | `/api/ClientAssociateService` | 1 |
| 7 | Client Contact | `client-contact` | yes | http | `/api/ClientContactService` | 9 |
| 8 | Client Note | `client-note` | yes | http | `/api/ClientNoteService` | 5 |
| 9 | Common Firm Configuration | `firm` | yes | http | `/api/FirmService` | 64 |
| 10 | Data Scan | `data-scan` | yes | http | `/tax/datascan/v1` | 4 |
| 11 | Document and Portal | `document` | yes | http | `/api/DocumentService` | 42 |
| 12 | Event Subscription Management API (BETA) | `event-subscription` | yes | http | `/eventSubscriptions` | 6 |
| 13 | EventNotificationsManagementAPI | `event-notification` | yes | http | `/EventNotification` | 11 |
| 14 | iQ | `iq` | yes | http | `/oipiqapi/oipiq/api/v2.0` | 11 |
| 15 | Notification | `notification` | yes | http | `/api/NotificationService` | 3 |
| 16 | Oip-data-access | `data-access` | yes | http | `/oipdataaccess` | 147 |
| 17 | Practice Billing and Accounts Receivable | `billing` | yes | http | `/api/PracticeService` | 2 |
| 18 | Practice Client Mailing List | `mailing-list` | yes | http | `/api/ClientMailing` | 11 |
| 19 | Practice Email Invoice Recipient | `email-invoice` | yes | http | `/practice/invoicepreference` | 2 |
| 20 | Practice Service Code Structure | `service-code` | yes | http | `/practice/servicecode` | 11 |
| 21 | Practice Time Capture | `time-capture` | yes | http | `/api/TimeCaptureService` | 20 |
| 22 | Practice Time Capture V2 | `time-capture-v2` | yes | http | `/api/TimeCaptureService/v2.0` | 5 |
| 23 | Staff | `staff` | yes | http | `/api/StaffService` | 27 |
| 24 | Tax Return eFile Status | `efile-status` | yes | http | `/api/ElfStatusService` | 8 |
| 25 | Tax Services V1 (Deprecated) | `tax-v1` | yes | http | `/api/TaxService` | 17 |
| 26 | Tax Services v2 | `tax` | yes | http | `/taxservices/oiptax` | 38 |
| 27 | TaxSearch | `tax-search` | yes | http | `/taxsearch/v1` | 2 |
| 28 | WK Axcess Scan Optimizer SignalR WebSocket Proxy | `scan-optimizer-signalr` | yes | http | `/scanoptimizer/signalr-ws` | 4 |
| 29 | Workflow Firm Services | `workflow-firm` | yes | http | `/vnext/Firm` | 19 |
| 30 | Workflow Scheduler Services | `workflow-scheduler` | yes | http | `/workflow/scheduler` | 5 |
| 31 | Workflow Task Services | `workflow-task` | yes | http | `/vnext/Task` | 57 |
| 32 | Workstream Projects | `workstream` | yes | http | `/api/WorkStreamService` | 6 |
| 33 | BBT PCSTool Prod | `bbt-pcs-tool` | no | http | `/prod/pcstool` | 44 |
| 34 | BBT Return Dashboard | `bbt-return-dashboard` | no | http | `/api/taxbbt/prod/returndashboard/v1` | 11 |
| 35 | BBT Return Manager | `bbt-return-manager` | no | http | `/api/taxbbt/prod/returnmanager/v1` | 83 |
| 36 | BBT TaxPrep | `bbt-tax-prep` | no | http | `/api/taxbbt/prod/taxprep/v1` | 31 |
| 37 | CCHIQ Web API v1.0 | `iq-event-manager` | no | http | `/axcess/iq/eventmanager/v1.0` | 87 |
| 38 | iQ Internal API | `iq-internal` | no | http | `/axcess/iq/event` | 17 |
| 39 | Licensing Service Api | `licensing` | no | http | `/api/licensing/v1` | 8 |
| 40 | NextGen-data-access | `nextgen-data-access` | no | http | `/DataAccessWebApi` | 3 |
| 41 | PermissionsAdministration | `permissions` | no | http | `/permissions` | 66 |
| 42 | Platform Demo | `platform-demo` | no | http | `/test-service` | 5 |
| 43 | Platform Demo - Secondary | `platform-demo-secondary` | no | http | `/test-service-secondary` | 5 |
| 44 | Practice Internal APIs | `practice-internal` | no | http | `/api/practice/internal` | 2 |
| 45 | Practice Invoicing | `practice-invoicing` | no | http | `/api/practice/invoices` | 2 |
| 46 | Practice TimeCapture Transactions | `time-capture-transactions` | no | http | `/api/practice/timecapture` | 27 |
| 47 | Practice Workflow Integration API Service | `practice-workflow` | no | http | `/practice/workflow` | 30 |
| 48 | Privileges | `privileges` | no | http | `/Privileges` | 4 |
| 49 | Profile Service v1 | `profile` | no | graphql | `/api/profileservice` | 0 |
| 50 | Publisher API | `publisher` | no | http | `/PublisherAPI` | 14 |
| 51 | QuickstartAPI | `quickstart` | no | http | `/QuickstartAPI/v1` | 67 |
| 52 | Realm Service | `realm` | no | http | `/RealmService` | 20 |
| 53 | Staff GraphQL | `staff-graphql` | no | http | `/api/staff/v1` | 1 |
| 54 | Tax Forms Usage | `tax-forms-usage` | no | http | `/forms` | 1 |
| 55 | Tax k1api | `tax-k1` | no | http | `/k1ix` | 35 |
| 56 | TaxPrepAPItpw-prod | `tax-prep` | no | http | `/tax/return/v1` | 84 |
| 57 | Virus Scan API | `virus-scan` | no | http | `/taxvirusscan/v1` | 5 |
| 58 | WK Axcess Scan Optimizer API | `scan-optimizer` | no | http | `/scanoptimizer/api` | 63 |
| 59 | WK Axcess Scan Optimizer generic API | `scan-optimizer-v2` | no | http | `/scanoptimizer/api/v2` | 3 |
| 60 | WK Axcess Scan Optimizer SignalR | `scan-optimizer-signalr-hub` | no | http | `/scanoptimizer/api/signalrhub` | 3 |
| 61 | WK Axcess Scan Optimizer SignalR Negotiate | `scan-optimizer-signalr-negotiate` | no | http | `/scanoptimizer/signalr-ws/negotiate` | 2 |
| 62 | wksupport | `wksupport` | no | http | `/wksupport` | 3 |
| 63 | Workflow Integration API Service | `workflow-integration` | no | http | `/workflow` | 5 |
| 64 | Workflow Migration API Services | `workflow-migration` | no | http | `/workflow/migration` | 47 |

The Audit Engagement and Profile Service APIs are GraphQL: they have no REST operations,
and the CLI exposes each as `<api> query --query <document>`.

# Listed APIs

## Audit Engagement API v1 (`audit-engagement-v1`)

GraphQL endpoint for audit engagement data (version 1).

GraphQL endpoint: `POST /audit/engagement/v1`. Command: `cch-practice-cli audit-engagement-v1 query`.

## Audit Engagement API v2 (`audit-engagement-v2`)

GraphQL endpoint for audit engagement data (version 2).

GraphQL endpoint: `POST /audit/engagement/v2`. Command: `cch-practice-cli audit-engagement-v2 query`.

## Authentication Login (`auth-login`)

Legacy username/password login that returns a session token. Works only for firms on the CCH Axcess login method; this CLI uses OAuth 2.0 instead.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `authenticates-the-user` | POST | `/v1.0/Authenticate` | Authenticates the user |
| `authenticates-the-user-azure` | POST | `/v1.0/AzureAuthenticate` | Azure - Authenticates the user. |
| `authenticates-the-user-mobile` | POST | `/v1.0/MobileAuthenticate` | Mobile - Authenticates the user. |

## Authentication Session and Password (`auth-session`)

Legacy session renewal and password management for firms on the CCH Axcess login method.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `change-password` | POST | `/v1.0/ChangePassword` | Change Password |
| `load-password-policy` | GET | `/v1.0/LoadPasswordPolicy` | Load Password Policy |
| `renew-the-authentication-session` | POST | `/v1.0/RenewAuthenticationSession` | Renew the Authentication Session |

## Client (`client`)

Clients of every type (individual, corporate, partnership, fiduciary and so on) and their addresses, emails, phones, favorites and responsible staff.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `creates-client-address` | POST | `/v1.0/Client/Address` | Creates Client Address |
| `creates-client-email` | POST | `/v1.0/Client/Email` | Creates Client Email |
| `creates-client-instant-messenger` | POST | `/v1.0/Client/InstantMessenger` | Creates Client Instant Messenger |
| `creates-client-phone` | POST | `/v1.0/Client/Phone` | Creates Client Phone |
| `creates-custom-clients` | POST | `/v1.0/Client/Custom` | Creates Custom Clients |
| `creates-employee-plan-clients` | POST | `/v1.0/Client/EmployeePlan` | Creates Employee Plan Clients |
| `creates-exempt-organization-clients` | POST | `/v1.0/Client/ExemptOrganization` | Creates Exempt Organization Clients |
| `creates-fiduciary-clients` | POST | `/v1.0/Client/Fiduciary` | Creates Fiduciary Clients |
| `creates-list-of-corporate-clients` | POST | `/v1.0/Client/Corporate` | Creates List of Corporate Clients |
| `creates-list-of-individual-clients` | POST | `/v1.0/Client/Individual` | Creates List of Individual Clients |
| `creates-partnership-clients` | POST | `/v1.0/Client/Partnership` | Creates Partnership Clients |
| `creates-sole-proprietorship-clients` | POST | `/v1.0/Client/SoleProprietorship` | Creates Sole Proprietorship Clients |
| `get-client-based-on-the-client-id` | GET | `/v1.0/Client/{CLIENTID}` | Get Client based on the Client Id |
| `get-client-based-on-the-client-id-and-client-sub-id` | GET | `/v1.0/Client?id={id}` | Get Client based on the Client Id and Client Sub Id |
| `get-client-details-based-on-the-client-guid` | GET | `/v1.0/Client/ClientGuid/{CLIENTGUID}` | Get Client details based on the Client Guid |
| `gets-a-list-of-favorite-clients` | POST | `/v1.0/Client/GetFavoriteClients` | Gets a List of Favorite Clients |
| `gets-modle-view-data-for-passed-parameter` | GET | `/v1.0/Client/RecentClients` | Gets Modle view data for passed parameter |
| `gets-the-client-address-list-based-on-the-client-id-and-sub-id` | GET | `/v1.0/Client/{CLIENTID}/{CLIENTSUBID}/AddressList` | Gets the Client Address List based on the Client Id and Sub Id. |
| `gets-the-client-address-list-based-on-the-client-id` | GET | `/v1.0/Client/{CLIENTID}/AddressList` | Gets the Client Address List based on the Client Id. |
| `gets-the-list-of-client-emails-based-on-the-client-id-and-sub-id` | GET | `/v1.0/Client/{CLIENTID}/{CLIENTSUBID}/EmailList` | Gets the List of Client Emails based on the Client Id and Sub Id |
| `gets-the-list-of-client-emails-based-on-the-client-id` | GET | `/v1.0/Client/{CLIENTID}/EmailList` | Gets the List of Client Emails based on the Client Id. |
| `gets-the-list-of-client-instant-messengers-based-on-the-client-id-and-sub-id` | GET | `/v1.0/Client/{CLIENTID}/{CLIENTSUBID}/InstantMessengerList` | Gets the List of Client Instant Messengers based on the Client Id and Sub Id |
| `gets-the-list-of-client-instant-messengers-based-on-the-client-id` | GET | `/v1.0/Client/{CLIENTID}/InstantMessengerList` | Gets the List of Client Instant Messengers based on the Client Id. |
| `gets-the-list-of-client-phones-based-on-the-client-id` | GET | `/v1.0/Client/{CLIENTID}/PhoneList` | Gets the List of Client Phones based on the Client Id |
| `gets-the-list-of-client-phones-based-on-the-client-id-and-sub-id` | GET | `/v1.0/Client/{CLIENTID}/{CLIENTSUBID}/PhoneList` | Gets the List of Client Phones based on the Client Id and Sub Id |
| `gets-the-list-of-responsible-staff` | GET | `/v1.0/Client/{CLIENTGUID}/ResponsibleStaffs` | Gets the list of Responsible staff |
| `manage-a-list-of-favorite-clients` | POST | `/v1.0/Client/ManageFavoriteClients` | Manage a List of Favorite Clients |
| `manage-responsible-staff-assignments-for-clients` | POST | `/v1.0/Client/ManageClientResponsibleStaffAssignments` | Manage responsible staff assignments for Clients |
| `mobile-client-search-clients-based-on-search-parameters` | POST | `/v1.0/MobileClient?action={action}` | Mobile Client - Search Clients based on search parameters |
| `search-clients-based-on-search-parameters` | POST | `/v1.0/Client?action={action}` | Search Clients based on search parameters |
| `updates-client-address` | PUT | `/v1.0/Client/Address` | Updates Client Address |
| `updates-client-email` | PUT | `/v1.0/Client/Email` | Updates Client Email |
| `updates-client-instant-messenger` | PUT | `/v1.0/Client/InstantMessenger` | Updates Client Instant Messenger |
| `updates-client-phone` | PUT | `/v1.0/Client/Phone` | Updates Client Phone |
| `updates-custom-clients` | PUT | `/v1.0/Client/Custom` | Updates Custom Clients |
| `updates-employee-plan-clients` | PUT | `/v1.0/Client/EmployeePlan` | Updates Employee Plan Clients |
| `updates-exempt-organization-clients` | PUT | `/v1.0/Client/ExemptOrganization` | Updates Exempt Organization Clients |
| `updates-fiduciary-clients` | PUT | `/v1.0/Client/Fiduciary` | Updates Fiduciary Clients |
| `updates-list-of-corporate-clients` | PUT | `/v1.0/Client/Corporate` | Updates List of Corporate Clients |
| `updates-list-of-individual-clients` | PUT | `/v1.0/Client/Individual` | Updates List of Individual Clients |
| `updates-partnership-clients` | PUT | `/v1.0/Client/Partnership` | Updates Partnership Clients |
| `updates-sole-proprietorship-clients` | PUT | `/v1.0/Client/SoleProprietorship` | Updates Sole Proprietorship Clients |

## Client Associate (`client-associate`)

Read-only lookup of the associates assigned to a client.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `gets-the-assigned-client-associate-details-based-on-the-client-guid` | GET | `/v1.0/ClientAssociate/{CLIENTGUID}` | Gets the assigned client associate details based on the Client Guid |

## Client Contact (`client-contact`)

Contacts that belong to a client organization: search, create, update, and link or unlink them from clients.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `assign-client-contact` | POST | `/v1.0/ClientContact/AssignClientContact` | Assign client contact |
| `create-client-contacts` | POST | `/v1.0/ClientContact` | Create Client contacts |
| `get-linked-clients` | GET | `/v1.0/ClientContact/GetLinkedClients/{clientContactGuid}` | Get linked clients |
| `gets-the-assigned-client-contacts-based-on-the-client-guid` | GET | `/v1.0/ClientContact/Assigned/{CLIENTGUID}` | Gets the Assigned Client Contacts based on the Client Guid |
| `gets-the-client-contact-assignment-details-based-on-the-client-guid` | GET | `/v1.0/ClientContact/Assignment/{CLIENTGUID}` | Gets the Client Contact Assignment details based on the Client Guid |
| `gets-the-client-contact-details-based-on-the-client-contact-guid` | GET | `/v1.0/ClientContact/{CLIENTCONTACTGUID}` | Gets the Client Contact details based on the Client Contact Guid |
| `gets-the-client-contact-details-based-on-the-client-guid` | POST | `/v1.0/ClientContacts` | Search client Contacts |
| `unassign-client-contact` | DELETE | `/v1.0/ClientContact/UnassignClientContact/{clientGuid}/{clientContactGuid}` | Unassign client contact |
| `update-client-contacts` | PUT | `/v1.0/ClientContact` | Update Client contacts |

## Client Note (`client-note`)

Free-text notes attached to a client: list, read, create, update and delete.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `create-client-notes` | POST | `/v1.0/ClientNote` | Create Client notes |
| `deletes-the-client-note-details` | DELETE | `/v1.0/DeleteClientNote` | Deletes the client note details |
| `get-the-client-note-details` | GET | `/v1.0/ClientNoteDetail/{CLIENTNOTEGUID}` | Get the client note details |
| `gets-the-client-note-details-based-on-the-client-guid` | GET | `/v1.0/ClientNote/{CLIENTGUID}` | Gets the client note details based on the Client Guid |
| `update-the-client-note-details` | PUT | `/v1.0/ClientNote` | Update the client note details |

## Common Firm Configuration (`firm`)

Firm-wide setup: offices, departments, regions, business units, teams and the lookup lists other requests refer to.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `create-firm-area-of-expertise` | POST | `/v1.0/Firm/FirmAreaOfExpertise` | Create firm Area of expertise |
| `create-firm-area-of-expertise-level` | POST | `/v1.0/Firm/FirmAreaOfExpertiseLevel` | Create firm Area of expertise level |
| `create-firm-client-staff-assignments` | POST | `/v1.0/Firm/FirmClientStaffAssignments` | Create firm Client Staff Assignments |
| `create-firm-contact-categories` | POST | `/v1.0/Firm/ContactCategories` | Create firm Contact Categories |
| `create-firm-departments` | POST | `/v1.0/Firm/FirmDepartments` | Create firm Departments |
| `create-firm-line-of-businesses` | POST | `/v1.0/Firm/FirmLineOfBusiness` | Create firm Line of businesses |
| `create-firm-note-categories` | POST | `/v1.0/Firm/FirmNoteCategories` | Create firm Note Categories |
| `create-firm-office` | POST | `/v1.0/Firm/FirmOffice` | Create firm Office |
| `create-firm-offices` | POST | `/v1.0/Firm/MultipleFirmOffice` | Create firm Offices |
| `create-firm-primary-service-types` | POST | `/v1.0/Firm/FirmPrimaryServiceTypes` | Create firm Primary service types |
| `create-firm-regions` | POST | `/v1.0/Firm/FirmRegions` | Create firm Regions |
| `get-all-address-types-within-the-firm` | GET | `/v1.0/Firm/AddressType` | Get all address types within the firm |
| `get-all-business-codes-within-the-firm` | GET | `/v1.0/Firm/BusinessCodes` | Get All Business Codes within the firm |
| `get-all-business-units-for-client-within-the-firm` | GET | `/v1.0/Firm/BusinessUnitsForClient/{OFFICEGUID}` | Get All BusinessUnits for client within the firm |
| `get-all-business-units-for-staff-within-the-firm` | GET | `/v1.0/Firm/BusinessUnitsForStaff/{OFFICEGUID}` | Get All BusinessUnits for staff within the firm |
| `get-all-client-classes-within-the-firm` | GET | `/v1.0/Firm/ClientClasses` | Get All Client Classes within the firm |
| `get-all-client-status-within-the-firm` | GET | `/v1.0/Firm/ClientStatus` | Get All Client Status within the firm |
| `get-all-contact-categories-within-the-firm` | GET | `/v1.0/Firm/ContactCategories` | Get All ContactCategories within the firm |
| `get-all-corporation-types-within-the-firm` | GET | `/v1.0/Firm/CorporationTypes` | Get All Corporation Types within the firm |
| `get-all-countries-within-the-firm` | GET | `/v1.0/Firm/Countries` | Get All Countries within the firm |
| `get-all-email-types-within-the-firm` | GET | `/v1.0/Firm/EmailType` | Get all email types within the firm |
| `get-all-fiduciary-types-within-the-firm` | GET | `/v1.0/Firm/FiduciaryTypes` | Get All Fiduciary Types within the firm |
| `get-all-firm-area-of-expertise-level-within-the-firm` | GET | `/v1.0/Firm/FirmAreaOfExpertiseLevel` | Get All Firm Area Of Expertise Level within the firm |
| `get-all-firm-area-of-expertise-within-the-firm` | GET | `/v1.0/Firm/FirmAreaOfExpertise` | Get All Firm Area Of Expertise within the firm |
| `get-all-firm-business-units-within-the-firm` | GET | `/v1.0/Firm/FirmBusinessUnits` | Get All Firm BusinessUnits within the firm |
| `get-all-firm-custom-client-types-within-the-firm` | GET | `/v1.0/Firm/FirmCustomClientTypes` | Get All Firm Custom Client Types within the firm |
| `get-all-firm-defaults-within-the-firm` | GET | `/v1.0/Firm/FirmDefaults` | Get All Firm Defaults within the firm |
| `get-all-firm-departments-within-the-firm` | GET | `/v1.0/Firm/FirmDepartments` | Get All Firm Departments within the firm |
| `get-all-firm-details-within-the-firm` | GET | `/v1.0/Firm/FirmDetails` | Get All Firm Details within the firm |
| `get-all-firm-line-of-business-within-the-firm` | GET | `/v1.0/Firm/FirmLineOfBusiness` | Get All Firm LineOfBusiness within the firm |
| `get-all-firm-note-categories-within-the-firm` | GET | `/v1.0/Firm/FirmNoteCategories` | Get All Firm Note Categories within the firm |
| `get-all-firm-offices-within-the-firm` | GET | `/v1.0/Firm/FirmOffices` | Get All Firm Offices within the firm |
| `get-all-firm-positions-within-the-firm` | GET | `/v1.0/Firm/FirmPositions` | Get All firm positions within the firm |
| `get-all-firm-regions-within-the-firm` | GET | `/v1.0/Firm/FirmRegions` | Get All Firm Regions within the firm |
| `get-all-hire-types-within-the-firm` | GET | `/v1.0/Firm/HireTypes` | Get All HireTypes within the firm |
| `get-all-honorifics-within-the-firm` | GET | `/v1.0/Firm/Honorifics` | Get All Honorifics within the firm |
| `get-all-instant-messenger-providers-within-the-firm` | GET | `/v1.0/Firm/InstantMessengerProvider` | Get all Instant Messenger Providers within the firm |
| `get-all-instant-messenger-types-within-the-firm` | GET | `/v1.0/Firm/InstantMessengerType` | Get all Instant Messenger types within the firm |
| `get-all-offices-for-client-within-the-firm` | GET | `/v1.0/Firm/OfficesForClient` | Get All Offices for client within the firm |
| `get-all-offices-for-staff-within-the-firm` | GET | `/v1.0/Firm/OfficesForStaff` | Get All Offices for staff within the firm |
| `get-all-organization-types-within-the-firm` | GET | `/v1.0/Firm/OrganizationTypes` | Get All Organization Types within the firm |
| `get-all-partnership-types-within-the-firm` | GET | `/v1.0/Firm/PartnershipTypes` | Get All Partnership Types within the firm |
| `get-all-phone-types-within-the-firm` | GET | `/v1.0/Firm/PhoneType` | Get all phone types within the firm |
| `get-all-salary-types-within-the-firm` | GET | `/v1.0/Firm/SalaryTypes` | Get All SalaryTypes within the firm |
| `get-all-staff-status-within-the-firm` | GET | `/v1.0/Firm/StaffStatus` | Get All Staff Status within the firm |
| `get-all-state-provinces-within-the-firm` | GET | `/v1.0/Firm/StateProvince` | Get All State provinces within the firm |
| `get-all-suffix-within-the-firm` | GET | `/v1.0/Firm/Suffix` | Get All Suffix within the firm |
| `get-all-teams-within-the-firm` | GET | `/v1.0/Firm/Teams` | Get All Teams within the firm |
| `get-employee-plan-sub-entity-types-within-the-firm` | GET | `/v1.0/Firm/EmployeePlanSubEntityTypes` | Get Employee Plan SubEntityTypes within the firm |
| `get-entity-field-labels-within-the-firm` | GET | `/v1.0/Firm/EntityFieldLabels` | Get Entity Field Labels within the firm |
| `get-firm-client-staff-assigments-within-the-firm` | GET | `/v1.0/Firm/FirmClientStaffAssignments` | Get Firm Client Staff Assigments within the firm |
| `get-firm-primary-service-types-within-the-firm` | GET | `/v1.0/Firm/FirmPrimaryServiceTypes` | Get Firm Primary Service Types within the firm |
| `get-security-groups-within-the-firm` | GET | `/v1.0/Firm/SecurityGroups` | Get Security Groups within the firm |
| `update-entity-field-labels` | PUT | `/v1.0/Firm/EntityFieldLabels` | Update Entity field labels |
| `update-firm-area-of-expertise` | PUT | `/v1.0/Firm/FirmAreaOfExpertise` | Update firm Area of expertise |
| `update-firm-area-of-expertise-level` | PUT | `/v1.0/Firm/FirmAreaOfExpertiseLevel` | Update firm Area of expertise level |
| `update-firm-client-staff-assignments` | PUT | `/v1.0/Firm/FirmClientStaffAssignments` | Update firm Client Staff Assignments |
| `update-firm-contact-categories` | PUT | `/v1.0/Firm/ContactCategories` | Update firm Contact Categories |
| `update-firm-departments` | PUT | `/v1.0/Firm/FirmDepartments` | Update firm Departments |
| `update-firm-line-of-businesses` | PUT | `/v1.0/Firm/FirmLineOfBusiness` | Update firm Line of businesses |
| `update-firm-note-categories` | PUT | `/v1.0/Firm/FirmNoteCategories` | Update firm Note Categories |
| `update-firm-office` | PUT | `/v1.0/Firm/FirmOffice` | Update firm Office |
| `update-firm-primary-service-types` | PUT | `/v1.0/Firm/FirmPrimaryServiceTypes` | Update firm Primary service types |
| `update-firm-regions` | PUT | `/v1.0/Firm/FirmRegions` | Update firm Regions |

## Data Scan (`data-scan`)

DataScan: list the defined scans, submit a scan request, poll its status and download its report.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-download-report` | GET | `/Report/{requestId}` | Download scan request's report. |
| `get-scans` | GET | `/Scans` | Get list of available scans |
| `get-scan-request-status` | GET | `/ScanRequest/{requestId}` | Get the status of the specified scan request |
| `post-submit-scan-request` | POST | `/ScanRequest` | Submit a scan request for a specific scan. |

## Document and Portal (`document`)

CCH Axcess Document and Portal: search, download, upload, check in/out, publish and approve files, plus file task assignments.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `approve-documents` | POST | `/v1.0/Document/Approve` | Approve documents |
| `checkin-the-document-based-on-document-guid` | POST | `/Transfer/v1.0/Document/{DOCUMENTGUID}?action=CheckIn` | Checkin the document based on document guid |
| `checkout-the-document-based-on-document-guid` | GET | `/Transfer/v1.0/Document/{DOCUMENTGUID}?action=CheckOut` | Checkout the document based on document guid |
| `create-task-assignments` | POST | `/v1.0/Document/CreateTaskAssignment` | Create task assignments |
| `delete-task-assignments-based-on-file-guid` | DELETE | `/v1.0/Document/DeleteTaskAssignment` | Delete task assignments based on file Guid |
| `download-the-document-based-on-document-guid` | GET | `/v1.0/Document/{DOCUMENTGUID}` | Download the document based on document guid |
| `email-file-as-attachment` | POST | `/v1.0/Document/EmailFile` | Email file as attachment |
| `get-all-documents-based-on-client-guid-and-paging` | POST | `/v1.0/Document/GetAllDocuments` | Get all documents based on Client Guid and Paging |
| `get-all-recent-documents` | GET | `/v1.0/Document/GetRecentDocuments` | Get all recent documents |
| `get-document-client-based-on-client-guid` | GET | `/v1.0/Document/GetDocumentClient/clientGuid` | Get document client based on Client Guid |
| `get-document-firm-configuration` | GET | `/v1.0/Document/GetDocumentFirmConfiguration` | Get Document Firm Configuration |
| `get-document-search-combine-operators` | GET | `/v1.0/Document/?action=GetDocumentSearchCombineOperators` | Get document search combine operators |
| `get-document-search-field-operators` | GET | `/v1.0/Document/?action=GetDocumentSearchOperators` | Get document search field operators |
| `get-document-search-filed-names` | GET | `/v1.0/Document/?action=GetDocumentSearchFieldNames` | Get document search Filed names |
| `get-filtered-data-based-on-client-guid` | GET | `/v1.0/Document/GetFilterData/clientGuid?id={CLIENTGUID}` | Get filtered data based on Client Guid |
| `get-folders-based-on-entity-type-and-id` | GET | `/v1.0/Document/GetFolders` | Get folders based on entity type and id |
| `get-portal-folders-based-on-the-entity-type-and-id` | GET | `/v1.0/Document/GetPortalFolders` | Get Portal folders based on the entity type and id |
| `get-portal-map-based-on-firm-int-id` | GET | `/v1.0/Document/GetPortalMapbyFirm/` | Get Portal Map based on Firm Int Id |
| `get-portal-map-based-on-portal-int-id` | GET | `/v1.0/Document/GetPortalMap/portalId?id={PORTALINTID}` | Get Portal Map based on Portal Int Id |
| `get-task-assignment-based-on-file-guid` | GET | `/v1.0/Document/GetTaskAssignment/{FILEGUID}` | Get task assignment based on File guid |
| `get-the-list-of-pending-documents-for-approval` | GET | `/v1.0/Document/GetPendingApprovalDocuments` | Get the list of pending documents for approval |
| `get-the-list-of-permitted-users` | GET | `/v1.0/Document/GetPermittedUserList` | Get the list of permitted users |
| `get-the-logged-in-user-details` | GET | `/v1.0/Document/GetLoggedUser` | Get the logged in user details |
| `gets-document-clients-based-on-passed-criteria` | GET | `/v1.0/Document/Client?action=Search` | Gets document clients based on passed criteria |
| `gets-the-classes-of-document-based-on-entity-type-and-entity-int-id` | GET | `/v1.0/Entity/Classes` | Gets the Classes of document based on EntityType and EntityIntID |
| `gets-the-classes-of-document-in-firm-level` | GET | `/v1.0/Firm/Classes` | Gets the Classes of document in Firm level |
| `gets-the-document-history-based-on-document-guid` | GET | `/v1.0/Document/{DOCUMENTGUID}/History` | Gets the Document history based on document guid |
| `gets-the-document-metadata-based-on-document-guid` | GET | `/v1.0/Document/{DOCUMENTGUID}/Metadata` | Gets the Document metadata based on document guid |
| `gets-the-document-types-in-firm-level` | GET | `/v1.0/Firm/DocumentTypes` | Gets the document types in Firm level |
| `gets-the-version-of-the-document-based-on-document-guid` | GET | `/v1.0/Document/{DOCUMENTGUID}/Versions` | Gets the version of the document based on document guid |
| `gets-the-years-of-document-in-firm-level` | GET | `/v1.0/Firm/Years` | Gets the years of document in Firm level |
| `mark-documents-as-in-review` | POST | `/v1.0/Document/MarkAsInReview` | Mark documents as in review |
| `publish-documents` | POST | `/v1.0/Document/?action=Publish` | Publish Documents |
| `reject-documents` | POST | `/v1.0/Document/Reject` | Reject documents |
| `request-clarification-for-documents` | POST | `/v1.0/Document/RequestForClarification` | Request clarification for documents |
| `search-document-based-on-advanced-criteria-and-get-the-list-of-search-results` | POST | `/v1.0/Document?action=AdvancedSearch` | Search document based on advanced criteria and get the list of Search results |
| `search-document-based-search-text-and-get-the-list-of-search-results` | GET | `/v1.0/Document?action=Search` | Search document based search text and get the list of Search results |
| `undo-checkout-document-based-on-document-guid-and-gets-the-document-metadata` | GET | `/v1.0/Document/{DOCUMENTGUID}?action=CancelCheckOut` | Undo Checkout document based on document guid and gets the Document metadata |
| `unpublish-file-based-on-file-guid` | GET | `/v1.0/Document/UnPublish/{FILEGUID}` | Unpublish file based on File guid |
| `update-document-metadata-to-document-system` | PUT | `/v1.0/Document/Metadata` | Update document metadata to document system |
| `update-task-assignments` | PUT | `/v1.0/Document/UpdateTaskAssignment` | Update task assignments |
| `upload-document-stream-related-to-document-guid` | POST | `/Transfer/v1.0/Document/?action=Upload` | Upload document stream related to document guid |

## Event Subscription Management API (BETA) (`event-subscription`)

BETA webhook subscriptions: discover the available events, then create, read, update or delete subscriptions.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `post-v1-subscription` | POST | `/v1/subscription` | Create subscriptions for specific events you want to be notified about |
| `delete-subscription` | DELETE | `/v1/subscription/{subscriptionId}` | Delete your existing subscription. |
| `get-subscription-details` | GET | `/v1/subscription/{subscriptionId}` | Fetch details of a particular subscription |
| `get-v1-discover-events` | GET | `/v1/discover/events` | Fetch details of all the events which you can subscribe. |
| `get-v1-subscription` | GET | `/v1/subscription` | Fetch details of all the subscriptions you have created |
| `update-subscription` | PUT | `/v1/subscription/{subscriptionId}` | Update your existing subscription. |

## EventNotificationsManagementAPI (`event-notification`)

Event notification subscriptions keyed by account number, with internal and external variants.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-discoverinternalevents` | GET | `/DiscoverInternalEvents` | Retrieves all publisher information asynchronously. |
| `post-internalsubscriptions-createsubscriptions` | POST | `/InternalSubscriptions/CreateSubscriptions` | The CreateSubscriptions API will help you to create subscriptions for specific events and account numbers. |
| `post-subscriptions` | POST | `/Subscriptions` | The CreateSubscriptions API will help you to create subscriptions for specific events and account numbers. |
| `delete-internalsubscriptions-deletesubscription` | DELETE | `/InternalSubscriptions/DeleteSubscription` | The DeleteSubscription API will help you to delete your existing subscriptions. |
| `delete-subscriptions` | DELETE | `/Subscriptions` | The DeleteSubscription API will help you to delete your existing subscriptions. |
| `get-internalsubscriptions-getallsubscriptions` | GET | `/InternalSubscriptions/GetAllSubscriptions` | The GetAllSubscriptions API will help you to fetch all the subscriptions specific to the account number. |
| `get-subscriptions-getallsubscriptions` | GET | `/Subscriptions/GetAllSubscriptions` | The GetAllSubscriptions API will help you to fetch all the subscriptions specific to the account number. |
| `get-internalsubscriptions-getsubscriptiondetails` | GET | `/InternalSubscriptions/GetSubscriptionDetails` | The GetSubscriptionDetails API will help you to fetch details of a particular subscription. |
| `get-subscriptions-getsubscriptiondetails` | GET | `/Subscriptions/GetSubscriptionDetails` | The GetSubscriptionDetails API will help you to fetch details of a particular subscription. |
| `put-internalsubscriptions-updatesubscription-subscriptionid` | PUT | `/InternalSubscriptions/Updatesubscription/{subscriptionId}` | The UpdateSubscription API will help you to update your existing subscriptions. |
| `put-subscriptions-subscriptionid` | PUT | `/Subscriptions/{subscriptionId}` | The UpdateSubscription API will help you to update your existing subscriptions. |

## iQ (`iq`)

CCH Axcess iQ: event landing pages (ELPs) and the clients each event affects.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-a-list-of-affected-clients-for-an-event` | POST | `/Clients/query` | Get a list of affected clients for an Event |
| `get-a-list-of-el-ps` | POST | `/Elps/query` | Get a list of ELPs |
| `get-a-list-of-offices` | GET | `/Offices` | Get a list of Offices |
| `get-a-list-of-positions` | GET | `/Positions` | Get a list of positions |
| `get-a-list-of-signers` | GET | `/Signers` | Get a list of Signers |
| `get-a-list-of-staff-assignments` | GET | `/StaffAssignments` | Get a list of StaffAssignments |
| `get-details-for-an-elp` | GET | `/Elps/{elpId}` | Get details for an ELP |
| `get-details-of-a-position-based-on-the-position-id` | GET | `/Positions/{positionId}` | Get details of a position based on the position Id |
| `get-details-of-a-staff-assignment-based-on-the-staff-assignment-id` | GET | `/StaffAssignments/{staffAssignmentId}` | Get details of a staff assignment based on the staff assignment Id |
| `get-elp-sevents-for-certain-client` | POST | `/ClientElps/{clientGuid}` | Get elps/events for certain client |
| `get-number-of-affected-clients-for-an-event` | POST | `/Clients/count` | Get number of affected clients for an Event |

## Notification (`notification`)

The signed-in user's notification inbox: search, mark and delete. Not a webhook.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `delete-notifications` | DELETE | `/v1.0/RecipientNotification/DeleteNotifications` | Delete Notifications |
| `gets-the-notification-list-based-on-search-criteria` | POST | `/v1.0/RecipientNotification/Search` | Gets the notification list based on search criteria |
| `update-notifications` | PUT | `/v1.0/RecipientNotification/UpdateNotifications` | Update Notifications |

## Oip-data-access (`data-access`)

Data-access extract requests: one POST <Entity>Request per data set and version, plus RequestStatus, RefreshStatus, RefreshDetails and Download.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `download` | GET | `/api/v1/Download?requestGuid={requestGuid}` | Download |
| `address-request-v1` | POST | `/api/v1/AddressRequest` | AddressRequest v1 |
| `address-request-v2` | POST | `/api/v2/AddressRequest` | AddressRequest v2 |
| `address-request-v3` | POST | `/api/v3/AddressRequest` | AddressRequest v3 |
| `ar-charges-request-v1` | POST | `/api/v1/ARChargesRequest` | ARChargesRequest v1 |
| `ar-charges-request-v2` | POST | `/api/v2/ARChargesRequest` | ARChargesRequest v2 |
| `ar-distribution-request-v1` | POST | `/api/v1/ARDistributionRequest` | ARDistributionRequest v1 |
| `ar-distribution-request-v2` | POST | `/api/v2/ARDistributionRequest` | ARDistributionRequest v2 |
| `ar-transaction-request-v1` | POST | `/api/v1/ARTransactionRequest` | ARTransactionRequest v1 |
| `ar-transaction-request-v2` | POST | `/api/v2/ARTransactionRequest` | ARTransactionRequest v2 |
| `ar-transaction-request-v3` | POST | `/api/v3/ARTransactionRequest` | ARTransactionRequest v3 |
| `banked-hours-request-v1` | POST | `/api/v1/BankedHoursRequest` | BankedHoursRequest v1 |
| `banked-hours-request-v2` | POST | `/api/v2/BankedHoursRequest` | BankedHoursRequest v2 |
| `business-hours-request-v1` | POST | `/api/v1/BusinessHoursRequest` | BusinessHoursRequest v1 |
| `client-associate-contact-request-v1` | POST | `/api/v1/ClientAssociateContactRequest` | ClientAssociateContactRequest v1 |
| `client-associate-contact-request-v2` | POST | `/api/v2/ClientAssociateContactRequest` | ClientAssociateContactRequest v2 |
| `client-associate-request-v1` | POST | `/api/v1/ClientAssociateRequest` | ClientAssociateRequest v1 |
| `client-associate-request-v2` | POST | `/api/v2/ClientAssociateRequest` | ClientAssociateRequest v2 |
| `client-billing-email-request-v1` | POST | `/api/v1/ClientBillingEmailRequest` | ClientBillingEmailRequest v1 |
| `client-billing-fee-agreement-request-v1` | POST | `/api/v1/ClientBillingFeeAgreementRequest` | ClientBillingFeeAgreementRequest v1 |
| `client-billing-fee-agreement-request-v2` | POST | `/api/v2/ClientBillingFeeAgreementRequest` | ClientBillingFeeAgreementRequest v2 |
| `client-billing-fee-agreement-request-v3` | POST | `/api/v3/ClientBillingFeeAgreementRequest` | ClientBillingFeeAgreementRequest v3 |
| `client-billing-fee-agreement-request-v4` | POST | `/api/v4/ClientBillingFeeAgreementRequest` | ClientBillingFeeAgreementRequest v4 |
| `client-client-ref-bridge-request-v1` | POST | `/api/v1/ClientClientRefBridgeRequest` | ClientClientRefBridgeRequest v1 |
| `client-client-ref-bridge-request-v2` | POST | `/api/v2/ClientClientRefBridgeRequest` | ClientClientRefBridgeRequest v2 |
| `client-contact-billing-email-v1` | POST | `/api/v1/ClientContactBillingEmail` | ClientContactBillingEmail v1 |
| `client-contact-request-v1` | POST | `/api/v1/ClientContactRequest` | ClientContactRequest v1 |
| `client-contact-request-v2` | POST | `/api/v2/ClientContactRequest` | ClientContactRequest v2 |
| `client-corp-request-v1` | POST | `/api/v1/ClientCorpRequest` | ClientCorpRequest v1 |
| `client-crs-request-v1` | POST | `/api/v1/ClientCRSRequest` | ClientCRSRequest v1 |
| `client-crs-request-v2` | POST | `/api/v2/ClientCRSRequest` | ClientCRSRequest v2 |
| `client-crs-request-v3` | POST | `/api/v3/ClientCRSRequest` | ClientCRSRequest v3 |
| `client-custom-client-type-request-v1` | POST | `/api/v1/ClientCustomClientTypeRequest` | ClientCustomClientTypeRequest v1 |
| `client-custom-field-request-v1` | POST | `/api/v1/ClientCustomFieldRequest` | ClientCustomFieldRequest v1 |
| `client-custom-field-request-v2` | POST | `/api/v2/ClientCustomFieldRequest` | ClientCustomFieldRequest v2 |
| `client-custom-field-request-v3` | POST | `/api/v3/ClientCustomFieldRequest` | ClientCustomFieldRequest v3 |
| `client-custom-id-number-request-v1` | POST | `/api/v1/ClientCustomIdNumberRequest` | ClientCustomIdNumberRequest v1 |
| `client-employee-plan-flat-request-v1` | POST | `/api/v1/ClientEmployeePlanFlatRequest` | ClientEmployeePlanFlatRequest v1 |
| `client-employeeplan-request-v1` | POST | `/api/v1/ClientEmployeeplanRequest` | ClientEmployeeplanRequest v1 |
| `client-employeeplan-request-v2` | POST | `/api/v2/ClientEmployeeplanRequest` | ClientEmployeeplanRequest v2 |
| `client-employeeplan-request-v3` | POST | `/api/v3/ClientEmployeeplanRequest` | ClientEmployeeplanRequest v3 |
| `client-fiduciary-request-v1` | POST | `/api/v1/ClientFiduciaryRequest` | ClientFiduciaryRequest v1 |
| `client-group-request-v1` | POST | `/api/v1/ClientGroupRequest` | ClientGroupRequest v1 |
| `client-group-request-v2` | POST | `/api/v2/ClientGroupRequest` | ClientGroupRequest v2 |
| `client-individual-request-v1` | POST | `/api/v1/ClientIndividualRequest` | ClientIndividualRequest v1 |
| `client-individual-request-v2` | POST | `/api/v2/ClientIndividualRequest` | ClientIndividualRequest v2 |
| `client-non-profit-request-v1` | POST | `/api/v1/ClientNonProfitRequest` | ClientNonProfitRequest v1 |
| `client-note-request-v1` | POST | `/api/v1/ClientNoteRequest` | ClientNoteRequest v1 |
| `client-partnershiprequest-v1` | POST | `/api/v1/ClientPartnershiprequest` | ClientPartnershiprequest v1 |
| `client-practice-request-v1` | POST | `/api/v1/ClientPracticeRequest` | ClientPracticeRequest v1 |
| `client-practice-request-v2` | POST | `/api/v2/ClientPracticeRequest` | ClientPracticeRequest v2 |
| `client-practice-request-v3` | POST | `/api/v3/ClientPracticeRequest` | ClientPracticeRequest v3 |
| `client-request-v1` | POST | `/api/v1/ClientRequest` | ClientRequest v1 |
| `client-request-v2` | POST | `/api/v2/ClientRequest` | ClientRequest v2 |
| `client-request-v3` | POST | `/api/v3/ClientRequest` | ClientRequest v3 |
| `client-sole-proprietorship-request-v1` | POST | `/api/v1/ClientSoleProprietorshipRequest` | ClientSoleProprietorshipRequest v1 |
| `client-tax-rate-v1` | POST | `/api/v1/ClientTaxRate` | ClientTaxRate v1 |
| `client-tax-rate-v2` | POST | `/api/v2/ClientTaxRate` | ClientTaxRate v2 |
| `cpe-course-credit-request-v1` | POST | `/api/v1/CPECourseCreditRequest` | CPECourseCreditRequest v1 |
| `cpe-request-v1` | POST | `/api/v1/CPERequest` | CPERequest v1 |
| `email-request-v1` | POST | `/api/v1/EmailRequest` | EmailRequest v1 |
| `email-request-v2` | POST | `/api/v2/EmailRequest` | EmailRequest v2 |
| `firm-form-request-v1` | POST | `/api/v1/FirmFormRequest` | FirmFormRequest v1 |
| `firm-form-request-v2` | POST | `/api/v2/FirmFormRequest` | FirmFormRequest v2 |
| `firm-form-request-v3` | POST | `/api/v3/FirmFormRequest` | FirmFormRequest v3 |
| `firm-reason-request-v1` | POST | `/api/v1/FirmReasonRequest` | FirmReasonRequest v1 |
| `firm-request-v1` | POST | `/api/v1/FirmRequest` | FirmRequest v1 |
| `firm-status-request-v1` | POST | `/api/v1/FirmStatusRequest` | FirmStatusRequest v1 |
| `firm-status-request-v2` | POST | `/api/v2/FirmStatusRequest` | FirmStatusRequest v2 |
| `im-address-request-v1` | POST | `/api/v1/ImAddressRequest` | ImAddressRequest v1 |
| `im-address-request-v2` | POST | `/api/v2/ImAddressRequest` | ImAddressRequest v2 |
| `interim-project-request-v1` | POST | `/api/v1/InterimProjectRequest` | InterimProjectRequest v1 |
| `interim-project-request-v2` | POST | `/api/v2/InterimProjectRequest` | InterimProjectRequest v2 |
| `interim-project-request-v3` | POST | `/api/v3/InterimProjectRequest` | InterimProjectRequest v3 |
| `interim-project-workstep-request-v1` | POST | `/api/v1/InterimProjectWorkstepRequest` | InterimProjectWorkstepRequest v1 |
| `interim-project-workstep-request-v2` | POST | `/api/v2/InterimProjectWorkstepRequest` | InterimProjectWorkstepRequest v2 |
| `interim-working-project-file-folder-audit-v1` | POST | `/api/v1/InterimWorkingProjectFileFolderAudit` | InterimWorkingProjectFileFolderAudit v1 |
| `interim-working-project-form-due-date-v1` | POST | `/api/v1/InterimWorkingProjectFormDueDate` | InterimWorkingProjectFormDueDate v1 |
| `interim-working-project-form-due-date-v2` | POST | `/api/v2/InterimWorkingProjectFormDueDate` | InterimWorkingProjectFormDueDate v2 |
| `interim-working-project-form-due-date-v3` | POST | `/api/v3/InterimWorkingProjectFormDueDate` | InterimWorkingProjectFormDueDate v3 |
| `interim-working-project-milestone-date-v1` | POST | `/api/v1/InterimWorkingProjectMilestoneDate` | InterimWorkingProjectMilestoneDate v1 |
| `interim-working-project-milestone-date-v2` | POST | `/api/v2/InterimWorkingProjectMilestoneDate` | InterimWorkingProjectMilestoneDate v2 |
| `interim-working-project-role-assignee-v1` | POST | `/api/v1/InterimWorkingProjectRoleAssignee` | InterimWorkingProjectRoleAssignee v1 |
| `interim-working-project-role-assignee-v2` | POST | `/api/v2/InterimWorkingProjectRoleAssignee` | InterimWorkingProjectRoleAssignee v2 |
| `interim-working-project-status-audit-v1` | POST | `/api/v1/InterimWorkingProjectStatusAudit` | InterimWorkingProjectStatusAudit v1 |
| `interim-working-project-status-audit-v2` | POST | `/api/v2/InterimWorkingProjectStatusAudit` | InterimWorkingProjectStatusAudit v2 |
| `interim-working-project-work-step-assignment-detail-v1` | POST | `/api/v1/InterimWorkingProjectWorkStepAssignmentDetail` | InterimWorkingProjectWorkStepAssignmentDetail v1 |
| `interim-working-project-work-step-assignment-detail-v2` | POST | `/api/v2/InterimWorkingProjectWorkStepAssignmentDetail` | InterimWorkingProjectWorkStepAssignmentDetail v2 |
| `invoice-note-request-v1` | POST | `/api/v1/InvoiceNoteRequest` | InvoiceNoteRequest v1 |
| `invoice-request-v1` | POST | `/api/v1/InvoiceRequest` | InvoiceRequest v1 |
| `invoice-request-v2` | POST | `/api/v2/InvoiceRequest` | InvoiceRequest v2 |
| `invoice-sales-tax-request-v1` | POST | `/api/v1/InvoiceSalesTaxRequest` | InvoiceSalesTaxRequest v1 |
| `mailing-list-assignment-request-v1` | POST | `/api/v1/MailingListAssignmentRequest` | MailingListAssignmentRequest v1 |
| `mailing-list-request-v1` | POST | `/api/v1/MailingListRequest` | MailingListRequest v1 |
| `phone-request-v1` | POST | `/api/v1/PhoneRequest` | PhoneRequest v1 |
| `phone-request-v2` | POST | `/api/v2/PhoneRequest` | PhoneRequest v2 |
| `productivity-goals-request-v1` | POST | `/api/v1/ProductivityGoalsRequest` | ProductivityGoalsRequest v1 |
| `project-bill-rate-detail-request-v1` | POST | `/api/v1/ProjectBillRateDetailRequest` | ProjectBillRateDetailRequest v1 |
| `project-bill-rate-request-v1` | POST | `/api/v1/ProjectBillRateRequest` | ProjectBillRateRequest v1 |
| `project-budget-request-v1` | POST | `/api/v1/ProjectBudgetRequest` | ProjectBudgetRequest v1 |
| `project-business-unit-history-request-v1` | POST | `/api/v1/ProjectBusinessUnitHistoryRequest` | ProjectBusinessUnitHistoryRequest v1 |
| `project-custom-field-request-v1` | POST | `/api/v1/ProjectCustomFieldRequest` | ProjectCustomFieldRequest v1 |
| `project-delivery-method-request-v1` | POST | `/api/v1/ProjectDeliveryMethodRequest` | ProjectDeliveryMethodRequest v1 |
| `project-linked-work-objects-request-v1` | POST | `/api/v1/ProjectLinkedWorkObjectsRequest` | ProjectLinkedWorkObjectsRequest v1 |
| `project-master-request-v1` | POST | `/api/v1/ProjectMasterRequest` | ProjectMasterRequest v1 |
| `project-master-request-v2` | POST | `/api/v2/ProjectMasterRequest` | ProjectMasterRequest v2 |
| `project-related-project-map-request-v1` | POST | `/api/v1/ProjectRelatedProjectMapRequest` | ProjectRelatedProjectMapRequest v1 |
| `refresh-details-v1` | GET | `/api/v1/RefreshDetails` | RefreshDetails v1 |
| `refresh-status-v1` | GET | `/api/v1/RefreshStatus` | RefreshStatus v1 |
| `request-status-v1` | GET | `/api/v1/RequestStatus` | RequestStatus v1 |
| `request-status-v2` | GET | `/api/v2/RequestStatus` | RequestStatus v2 |
| `service-code-category-request-v1` | POST | `/api/v1/ServiceCodeCategoryRequest` | ServiceCodeCategoryRequest v1 |
| `service-code-rate-request-v1` | POST | `/api/v1/ServiceCodeRateRequest` | ServiceCodeRateRequest v1 |
| `service-code-request-v1` | POST | `/api/v1/ServiceCodeRequest` | ServiceCodeRequest v1 |
| `service-code-request-v2` | POST | `/api/v2/ServiceCodeRequest` | ServiceCodeRequest v2 |
| `service-code-sub-category-request-v1` | POST | `/api/v1/ServiceCodeSubCategoryRequest` | ServiceCodeSubCategoryRequest v1 |
| `service-code-tax-rate-request-v1` | POST | `/api/v1/ServiceCodeTaxRateRequest` | ServiceCodeTaxRateRequest v1 |
| `staff-address-request-v1` | POST | `/api/v1/StaffAddressRequest` | StaffAddressRequest v1 |
| `staff-allowance-request-v1` | POST | `/api/v1/StaffAllowanceRequest` | StaffAllowanceRequest v1 |
| `staff-bill-rate-request-v1` | POST | `/api/v1/StaffBillRateRequest` | StaffBillRateRequest v1 |
| `staff-business-hours-request-v1` | POST | `/api/v1/StaffBusinessHoursRequest` | StaffBusinessHoursRequest v1 |
| `staff-custom-field-request-v1` | POST | `/api/v1/StaffCustomFieldRequest` | StaffCustomFieldRequest v1 |
| `staff-email-request-v1` | POST | `/api/v1/StaffEmailRequest` | StaffEmailRequest v1 |
| `staff-im-address-request-v1` | POST | `/api/v1/StaffIMAddressRequest` | StaffIMAddressRequest v1 |
| `staff-note-request-v1` | POST | `/api/v1/StaffNoteRequest` | StaffNoteRequest v1 |
| `staff-phone-request-v1` | POST | `/api/v1/StaffPhoneRequest` | StaffPhoneRequest v1 |
| `staff-request-v1` | POST | `/api/v1/StaffRequest` | StaffRequest v1 |
| `staff-request-v2` | POST | `/api/v2/StaffRequest` | StaffRequest v2 |
| `staffskill-request-v1` | POST | `/api/v1/StaffskillRequest` | StaffskillRequest v1 |
| `staff-team-request-v1` | POST | `/api/v1/StaffTeamRequest` | StaffTeamRequest v1 |
| `tax-rate-effective-request-v1` | POST | `/api/v1/TaxRateEffectiveRequest` | TaxRateEffectiveRequest v1 |
| `tax-rate-request-v1` | POST | `/api/v1/TaxRateRequest` | TaxRateRequest v1 |
| `tax-signer-request-v1` | POST | `/api/v1/TaxSignerRequest` | TaxSignerRequest v1 |
| `tax-signer-request-v2` | POST | `/api/v2/TaxSignerRequest` | TaxSignerRequest v2 |
| `wip-custom-field-request-v1` | POST | `/api/v1/WIPCustomFieldRequest` | WIPCustomFieldRequest v1 |
| `wip-log-request-v1` | POST | `/api/v1/WIPLogRequest` | WIPLogRequest v1 |
| `wip-log-request-v2` | POST | `/api/v2/WIPLogRequest` | WIPLogRequest v2 |
| `wip-note-request-v1` | POST | `/api/v1/WIPNoteRequest` | WIPNoteRequest v1 |
| `wip-request-v1` | POST | `/api/v1/WIPRequest` | WIPRequest v1 |
| `wip-request-v2` | POST | `/api/v2/WIPRequest` | WIPRequest v2 |
| `wip-write-up-down-request-v1` | POST | `/api/v1/WipWriteUpDownRequest` | WipWriteUpDownRequest v1 |
| `wip-write-up-down-request-v2` | POST | `/api/v2/WipWriteUpDownRequest` | WipWriteUpDownRequest v2 |
| `wip-write-up-down-request-v3` | POST | `/api/v3/WipWriteUpDownRequest` | WipWriteUpDownRequest v3 |
| `work-location-request-v1` | POST | `/api/v1/WorkLocationRequest` | WorkLocationRequest v1 |
| `workstream-product-note-v1` | POST | `/api/v1/WorkstreamProductNote` | WorkstreamProductNote v1 |
| `workstream-product-note-v2` | POST | `/api/v2/WorkstreamProductNote` | WorkstreamProductNote v2 |
| `workstream-product-note-v3` | POST | `/api/v3/WorkstreamProductNote` | WorkstreamProductNote v3 |

## Practice Billing and Accounts Receivable (`billing`)

Practice billing: a client's open invoices, current receivable balance and invoice details.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-current-balance-and-invoice-details` | GET | `/v1.0/Practice/CurrentBalanceAndInvoice/{CLIENTGUID}` | Get current balance and invoice details |
| `get-open-invoices` | POST | `/v1.0/Practice/OpenInvoices` | Get open invoices |

## Practice Client Mailing List (`mailing-list`)

Practice mailing lists: the firm's lists, their recipients, and which lists a client or client contact is on.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `add-update-delete-mailing-list-for-client` | POST | `/clientServices/managemailinglistforclient` | Add, Update, Delete mailing list for client |
| `add-update-delete-mailing-list-for-client-contact` | POST | `/clientServices/managemailinglistforclientcontact` | Add, Update, Delete mailing list for client contact |
| `add-update-delete-recipients-of-mailing-list` | POST | `/FAMSdkAPI/api/v1/mailinglistrecipients` | Add, Update, Delete recipients of mailing list |
| `delete-mailing-list` | POST | `/firmServices/DeleteMailingList` | Delete mailing list |
| `get-all-firm-mailing-lists` | GET | `/firmServices/getfirmmailinglist` | Get all firm mailing lists |
| `get-firm-mailing-list-by-guid` | GET | `/firmServices/getfirmmailinglistbyguid` | Get firm mailing list by guid |
| `get-firm-mailing-list-recipients` | POST | `/firmServices/getrecipientsformailinglist` | Get Firm Mailing List Recipients |
| `get-firm-mailing-lists-for-client` | GET | `/clientServices/getmailinglistforclient` | Get Firm Mailing Lists for client |
| `get-mailing-lists-for-client-contact` | GET | `/clientServices/Getmailinglistforclientcontact` | Get mailing lists for client contact |
| `insert-new-mailing-list` | POST | `/firmServices/createfirmmailinglistn` | Insert new Mailing List |
| `update-mailing-list` | POST | `/firmServices/UpdateMailingListN` | Update mailing list |

## Practice Email Invoice Recipient (`email-invoice`)

Practice email invoice and statement preferences: read one client's, or update many in a batch.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `batch-process-email-invoice-preference` | POST | `/api/v1.0/EmailInvoicePreference` | BatchProcessEmailInvoicePreference |
| `get-email-invoice-preference` | GET | `/api/v1.0/EmailInvoicePreference/{clientGuid}` | GetEmailInvoicePreference |

## Practice Service Code Structure (`service-code`)

Practice service code structure: categories, subcategories, service codes, and the bill rate, tax rate and service class lookups.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `add-category` | POST | `/api/v1.0/CategoryAndSubCategory/AddCategory` | AddCategory |
| `add-service-code` | POST | `/api/v1.0/ServiceCode/AddServiceCode` | AddServiceCode |
| `add-sub-category` | POST | `/api/v1.0/CategoryAndSubCategory/AddSubCategory` | AddSubCategory |
| `get-all-category-by-firm-guid` | GET | `/api/v1.0/CategoryAndSubCategory/GetAllCategoryByFirmGuid` | GetAllCategoryByFirmGuid |
| `get-bill-rates` | GET | `/api/v1.0/ServiceCode/GetBillRates` | GetBillRates |
| `get-service-class` | GET | `/api/v1.0/ServiceCode/GetServiceClass` | GetServiceClass |
| `get-service-codes` | GET | `/api/v1.0/ServiceCode/GetServiceCodes` | GetServiceCodes |
| `get-tax-rates` | GET | `/api/v1.0/ServiceCode/GetTaxRates` | GetTaxRates |
| `update-category` | PUT | `/api/v1.0/CategoryAndSubCategory/UpdateCategory` | UpdateCategory |
| `update-service-code` | PUT | `/api/v1.0/ServiceCode/UpdateServiceCode` | UpdateServiceCode |
| `update-sub-category` | PUT | `/api/v1.0/CategoryAndSubCategory/UpdateSubCategory` | UpdateSubCategory |

## Practice Time Capture (`time-capture`)

Practice time entry: save, retrieve, delete and change the status of time transactions and CPE credits, with the client, project, service code and workstep lookups.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `calculates-the-adjusted-rate-and-amount` | POST | `/v1.0/TimeCapture/CalculateAdjustedRateAndAmount` | Calculates the adjusted rate and amount |
| `creates-cpe-course-credit` | POST | `/v1.0/TimeCapture/CreateCPECourseCredit` | Creates CPECourseCredit |
| `deletes-the-transaction` | POST | `/v1.0/TimeCapture/DeleteTransaction` | Deletes the transaction |
| `get-client-details` | GET | `/v1.0/TimeCapture/GetClientDetail/clientGuid?id={CLIENTGUID}` | Get client details |
| `get-client-lookup` | POST | `/v1.0/TimeCapture/GetClientLookup` | Get Client Lookup |
| `get-cpe-category-for-logged-in-firm` | GET | `/v1.0/TimeCapture/GetAllCPECategory` | Get CPE category for logged in firm |
| `get-cpe-jurisdiction` | GET | `/v1.0/TimeCapture/GetCPEJurisdiction?Guid={STAFFGUID}` | Get CPE Jurisdiction |
| `get-cpe-type-for-logged-in-firm` | GET | `/v1.0/TimeCapture/GetAllCPEType` | Get CPE type for logged in firm |
| `get-project-lookup` | POST | `/v1.0/TimeCapture/GetProjectLookUp` | Get Project Lookup |
| `get-reason-code-lookup` | POST | `/v1.0/TimeCapture/GetReasonCodeLookUp` | Get Reason Code Lookup |
| `get-service-code-lookup` | POST | `/v1.0/TimeCapture/GetServiceCodeLookup` | Get Service Code Lookup |
| `get-time-capture-custom-fields` | GET | `/v1.0/TimeCapture/GetTimeCaptureCustomFields` | Get TimeCapture CustomFields |
| `get-time-capture-user-settings` | GET | `/v1.0/TimeCapture/GetTimeCaptureUserSettings` | Get TimeCapture User settings |
| `get-work-location-lookup` | GET | `/v1.0/TimeCapture/GetWorkLocationLookup?includeNoSel={INCLUDENOSELECTION}` | Get Work Location Lookup |
| `get-workstep-look-up` | POST | `/v1.0/TimeCapture/GetWorkstepLookUp` | Get Workstep LookUp |
| `retrieves-cpe-course-credit` | POST | `/v1.0/TimeCapture/RetrieveCPECourseCredit` | Retrieves CPECourseCredit |
| `retrieves-the-transaction` | POST | `/v1.0/TimeCapture/RetrieveTransaction` | Retrieves the transaction |
| `saves-the-transaction` | POST | `/v1.0/TimeCapture/SaveTransaction` | Saves the transaction |
| `updates-cpe-course-credit` | POST | `/v1.0/TimeCapture/UpdateCPECourseCredit` | Updates CPECourseCredit |
| `updates-the-time-capture-status` | POST | `/v1.0/TimeCapture/UpdateTimeCaptureStatus` | Updates the TimeCapture Status |

## Practice Time Capture V2 (`time-capture-v2`)

Practice time entry v2: transactions plus firm roles and Workflow task and checklist lookups.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-firm-roles` | GET | `/TimeCapture/GetFirmRoles` | GetFirmRoles |
| `get-workflow-check-list-look-up` | POST | `/TimeCapture/GetWorkflowCheckListLookUp` | GetWorkflowCheckListLookUp |
| `get-work-flow-task-look-up` | POST | `/TimeCapture/GetWorkFlowTaskLookUp` | GetWorkFlowTaskLookUp |
| `retrieve-transaction` | POST | `/TimeCapture/RetrieveTransaction` | RetrieveTransaction |
| `save-transaction` | POST | `/TimeCapture/SaveTransaction` | SaveTransaction |

## Staff (`staff`)

Firm staff and tax return signers: search, read, create and update, including addresses, emails and phones.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `create-signer` | POST | `/v1.0/Staff/Signer` | Create Signer |
| `creates-staff` | POST | `/v1.0/Staff` | Creates Staff |
| `creates-staff-address` | POST | `/v1.0/Staff/Address` | Creates Staff Address |
| `creates-staff-email` | POST | `/v1.0/Staff/Email` | Creates Staff Email |
| `creates-staff-instant-messenger` | POST | `/v1.0/Staff/InstantMessenger` | Creates Staff Instant Messenger |
| `creates-staff-phone` | POST | `/v1.0/Staff/Phone` | Creates Staff Phone |
| `get-ad-sync-mapped-restricted-fields` | GET | `/v1.0/Staff/RestrictedFields` | Get ADSync Mapped Restricted Fields |
| `get-all-staff-for-lookup` | GET | `/v1.0/Staff/GetAllStaffForLookUp` | Get All staff for Lookup |
| `get-logged-in-user-staff-details` | GET | `/v1.0/staff/profile` | Get logged in user staff details |
| `get-signer-by-staff-guid` | GET | `/v1.0/Staff/{STAFFGUID}/Signer` | Get Signer By Staff Guid |
| `get-signer-country` | GET | `/v1.0/Staff/Signer/Country` | Get Signer Country |
| `get-signer-designation-codes` | GET | `/v1.0/Staff/Signer/Designation` | Get Signer Designation Codes |
| `get-signer-location` | GET | `/v1.0/Staff/Signer/Location` | Get Signer Location |
| `get-signer-nytprin-exclusion-codes` | GET | `/v1.0/Staff/Signer/NYTPRIN` | Get Signer NYTPRIN Exclusion Codes |
| `get-staff-based-on-the-staff-id` | GET | `/v1.0/Staff?id={STAFFID}` | Get staff based on the staff Id |
| `get-staff-organizational-team` | GET | `/v1.0/staff/{STAFFID}/teams` | Get staff organizational team |
| `gets-the-list-of-staff-emails-based-on-the-staff-id` | GET | `/v1.0/Staff/{STAFFID}/EmailList` | Gets the List of Staff Emails based on the Staff Id |
| `gets-the-list-of-staff-instant-messengers-based-on-the-staff-id` | GET | `/v1.0/Staff/{STAFFID}/InstantMessengerList` | Gets the List of Staff Instant Messengers based on the Staff Id |
| `gets-the-list-of-staff-phones-based-on-the-staff-id` | GET | `/v1.0/Staff/{STAFFID}/PhoneList` | Gets the List of Staff Phones based on the Staff Id |
| `gets-the-staff-address-list-based-on-the-staff-id` | GET | `/v1.0/Staff/{STAFFID}/AddressList` | Gets the staff Address List based on the Staff Id |
| `search-for-staff` | POST | `/v1.0/Staff?action=Search` | Search for Staff |
| `update-signer` | PUT | `/v1.0/Staff/Signer` | Update Signer |
| `updates-staff` | PUT | `/v1.0/Staff` | Updates Staff |
| `updates-staff-address` | PUT | `/v1.0/Staff/Address` | Updates Staff Address |
| `updates-staff-email` | PUT | `/v1.0/Staff/Email` | Updates Staff Email |
| `updates-staff-instant-messenger` | PUT | `/v1.0/Staff/InstantMessenger` | Updates Staff Instant Messenger |
| `updates-staff-phone` | PUT | `/v1.0/Staff/Phone` | Updates Staff Phone |

## Tax Return eFile Status (`efile-status`)

Electronic filing status of tax returns: status changes by account, client or return, plus history, rejections and schema errors.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `gets-the-elf-return-history-details` | GET | `/v1.0/ElfStatus/History?ReturnId={ReturnId}` | Gets the Elf return history details based on the return Id |
| `gets-the-elf-return-rejection-details` | GET | `/v1.0/ElfStatus/Reject?ReturnId={ReturnId}` | Gets the Elf return rejection details based on the return Id |
| `gets-the-elf-return-schema-error-details` | GET | `/v1.0/ElfStatus/SchemaError?ReturnId={ReturnId}` | Gets the Elf return schema error details based on the return Id |
| `gets-the-elf-status-based-on-list-of-clients` | POST | `/v1.0/ElfStatus/Client` | Gets the Elf status based on list of clients |
| `gets-the-elf-status-based-on-list-of-returns` | POST | `/v1.0/ElfStatus/Return` | Gets the Elf status based on list of returns |
| `gets-the-elf-status-based-on-one-account` | POST | `/v1.0/ElfStatus/Account` | Gets the Elf status based on one account |
| `gets-the-elf-status-based-on-the-client-id` | GET | `/v1.0/ElfStatus/Client?id={id}` | Gets the Elf status based on the client Id |
| `gets-the-elf-status-based-on-the-return-id` | GET | `/v1.0/ElfStatus/Return?id={id}` | Gets the Elf status based on the return Id |

## Tax Services V1 (Deprecated) (`tax-v1`)

DEPRECATED first version of the tax API; use `tax` for new work. Return lists, lookups, and import or export of return data.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `download-tax-return-data-to-xml` | GET | `/v1.0/DownloadTaxReturnDataXml/{batchGuid}` | Download tax return data to xml |
| `export-tax-data-to-file` | GET | `/v1.0/ExportTaxData/{batchGuid}` | Export tax data to file |
| `export-tax-return-data-async` | POST | `/v1.0/ExportTaxReturnDataAsync` | Export tax return data |
| `export-tax-return-data-sync` | POST | `/v1.0/ExportTaxReturnDataSync` | Export tax return data sync |
| `export-tax-return-data-xml-async` | POST | `/v1.0/ExportTaxReturnDataXmlAsync` | Export tax return data xml async |
| `get-batch-detail` | GET | `/v1.0/GetBatchDetail/{batchGuid}` | Get Batch Detail |
| `get-batch-item-log` | GET | `/v1.0/GetBatchItemLog/{batchItemGuid}` | Get Batch Item Log |
| `get-licensed-tax-years` | GET | `/v1.0/LicensedTaxYears` | Get licensed tax years |
| `get-offices-and-its-business-units` | GET | `/v1.0/Offices` | Get Offices and its business units |
| `get-return-configurations` | GET | `/v1.0/ReturnConfigurations` | Get return configurations |
| `get-return-groups` | GET | `/v1.0/ReturnGroups` | Get Return groups |
| `get-return-templates` | POST | `/v1.0/GetReturnTemplates` | Get Return Templates |
| `get-returns` | POST | `/v1.0/GetReturns` | Get Returns |
| `get-signers` | GET | `/v1.0/Signers` | Get Signers |
| `import-tax-return-data-async` | POST | `/v1.0/ImportTaxReturnDataAsync` | Import Tax Return Data Async |
| `import-tax-return-data-sync` | POST | `/v1.0/ImportTaxReturnDataSync` | Import Tax Return Data Sync |
| `import-tax-return-data-xml-async` | POST | `/v1.0/ImportTaxReturnDataXmlAsync` | Import Tax Return Data XML Async |

## Tax Services v2 (`tax`)

Tax returns (current API): list, calculate, print, import, export, roll forward, e-file, unlock and audit. Some operations need extra licensing.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-batch-status` | GET | `/api/v1/BatchStatus` | Check status of the submitted batch job |
| `post-return-save-as` | POST | `/api/v1/ReturnSaveAs` | Create a new version of the provided return. |
| `delete-returns` | DELETE | `/api/v1/Returns` | Delete the provided list of returns. |
| `post-return-complexity-factors` | POST | `/api/v1/ReturnComplexityFactors` | Produce a list of return complexity factors for the provided returns |
| `get-return-tax-jurisdiction` | GET | `/api/v1/ReturnTaxJurisdiction?returnIds={returnIds}` | Produce a list of tax jurisdiction authorities of the provided returns |
| `get-elf-release-candidate` | GET | `/api/v1/ELFReleaseCandidates` | Retrieve a list of e-file units and their corresponding status |
| `post-return-latest-history` | POST | `/api/v1/ReturnLatestHistory` | Retrieve the latest occurrence of the activity on the provided list of returns |
| `get-batch-output-files` | GET | `/api/v1/BatchOutputFiles` | Retrieve the list of batch item and the generated files for download for a given batch guid |
| `get-returns` | GET | `/api/v1/Returns` | Retrieve the list of returns. |
| `get-elf-return-units` | GET | `/api/v1/ELFReturnUnits` | Retrieve the list of tax authorities for a given return. |
| `get-return-status-lookup` | GET | `/api/v1/ReturnStatus` | Retrieve the list of tax return status lookup |
| `get-print-sets` | GET | `/api/v1/PrintSets` | Retrieve the list of the print sets on a given tax year. |
| `get-return-configuration` | GET | `/api/v1/ReturnConfiguration` | Retrieve the list of the return configuration sets that are setup for the firm. |
| `get-batch-item-log` | GET | `/api/v1/BatchItemLog` | Retrieve the processing logs for a given batch item identifier. |
| `post-return-prohibit-changes` | POST | `/api/v1/ReturnProhibitChanges` | Retrieve the prohibit changes status of the provided list of returns |
| `get-return-sections` | GET | `/api/v1/ReturnSections` | Retrieve the return sections. |
| `get-split-joint-return` | GET | `/api/v1/SplitJointReturn` | Retrieve the status of split joint return request. |
| `get-elf-status` | GET | `/api/v1/ElfStatus` | Retrieve the status of the e-filed returns |
| `get-elf-upload-status` | GET | `/api/v1/ELFUploadStatus` | Retrieve the status of upload and hold e-file request. |
| `get-unlock-return` | GET | `/api/v1/UnlockReturn?returnIds={returnIds}` | Retrieve unlock status of the provided returns. |
| `get-return-templates` | GET | `/api/v1/ReturnTemplates` | Return the list of tax return templates on a given tax year and return type. |
| `get-batch-output-download-files` | GET | `/api/v1/BatchOutputDownloadFile` | Stream the requested file. |
| `post-returns-import-batch` | POST | `/api/v1/ReturnsImportBatch` | Submit a list of files for importing data to returns |
| `put-returns-import-batch` | PUT | `/api/v1/ReturnsImportBatch` | Submit a list of files for importing data to returns and updating their return configuration set. |
| `post-calculate-return` | POST | `/api/v1/CalculateReturn` | Submit a list of returns for calculation |
| `post-returns-export-batch` | POST | `/api/v1/ReturnsExportBatch` | Submit a list of returns for export |
| `post-print-batch` | POST | `/api/v1/PrintBatch` | Submit a list of returns for print. |
| `post-batch-efile-extension` | POST | `/api/v1/BatchEFileExtension` | Submit a list of returns that have zero balance due for e-file extensions |
| `post-roll-forward-batch` | POST | `/api/v1/RollForwardBatch` | Submit a list of returns to roll forward |
| `post-split-joint-return` | POST | `/api/v1/SplitJointReturn` | Submit a split joint return request |
| `post-elf-release-returns` | POST | `/api/v1/ELFReleaseReturns` | Submit the e-file release candidates to E-File system for releasing to IRS |
| `post-return-sections` | POST | `/api/v1/ReturnSections` | Submit the return to prepare the return sections |
| `put-unlock-return` | PUT | `/api/v1/UnlockReturn` | Unlock Return |
| `put-return-prohibit-changes` | PUT | `/api/v1/ReturnProhibitChanges` | Update the prohibit changes status of a return. |
| `update-return-description` | PUT | `/api/v1/Returns` | Update the return description. |
| `post-returns-status` | POST | `/api/v1/ReturnStatus` | Update the return status of the provided list of returns |
| `post-elf-upload-and-hold` | POST | `/api/v1/ELFUploadAndHold` | Upload the return units to E-File System and hold it there for releasing later to taxing authority. |
| `post-user-audit` | POST | `/api/v1/UserAudit` | Verify user actions based on the provided period and return activities. |

## TaxSearch (`tax-search`)

TaxSearch: one search operation and a health check.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `post-api-search` | POST | `/api/Search` | /api/Search - POST |
| `get-health` | GET | `/Health` | /Health - GET |

## WK Axcess Scan Optimizer SignalR WebSocket Proxy (`scan-optimizer-signalr`)

SignalR transport endpoints for Axcess Scan Optimizer (poll, send, abort), all at the API root.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `signal-r-client-delete` | DELETE | `/` | SignalR client poll abort |
| `signal-r-client-get` | GET | `/` | SignalR client poll or server-sent events |
| `signal-r-client-preflight` | OPTIONS | `/` | SignalR client preflight |
| `signal-r-client-post` | POST | `/` | SignalR client send |

## Workflow Firm Services (`workflow-firm`)

Firm configuration held in CCH Axcess Workflow: task types, categories, roles, statuses, branches, checklist templates and deliverables.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-branch` | GET | `/branch` | API to get firm branch details |
| `get-category` | GET | `/category` | API to get firm category |
| `get-v21-category` | GET | `/v2.1/Firm/category` | API to get firm category |
| `get-checklisttemplates` | GET | `/checklisttemplates` | API to get firm checklist templates |
| `get-clienttype` | GET | `/clienttype` | API to get firm client type |
| `get-firm-details` | GET | `/` | API to get firm details |
| `extension-details` | GET | `/extensionattributes` | API to get firm extension attributes |
| `get-roles` | GET | `/roles` | API to get firm roles |
| `get-v21-roles` | GET | `/v2.1/Firm/roles` | API to get firm roles with default rolenames |
| `get-fsdeliverables-tasktypeid` | GET | `/fsdeliverables/{taskTypeId}` | API to get Firm Specific Deliverables(FSD) |
| `get-statedeliverables` | GET | `/statedeliverables` | API to get Firm StateDeliverables |
| `get-statuses-categoryid` | GET | `/statuses/{categoryId}` | API to get firm Status by categoryId |
| `get-statuslist` | GET | `/statuslist` | API to get firm Status lists |
| `get-suffix` | GET | `/suffix` | API to get firm suffix |
| `get-tasktypes` | GET | `/tasktypes` | API to get firm task types |
| `get-v21-task-types` | GET | `/v2.1/Firm/tasktypes` | API to get firm task types including taskTypeId |
| `post-deliverables-search` | POST | `/deliverables/search` | API to search unified deliverables for the authenticated firm. |
| `create-fsd-deliverable` | POST | `/deliverables` | Creates a new Firm Specific Deliverable (FSD). |
| `update-fsd-deliverable` | PATCH | `/deliverables/{jurisdictionId}` | Updates the existing Firm Specific Deliverable (FSD). |

## Workflow Scheduler Services (`workflow-scheduler`)

Workflow scheduler: job codes and task or non-task bookings.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `post-v1-bookings` | POST | `/v1/Bookings` | Create Task/Non-Task based booking |
| `delete-v1-bookings-bookingid` | DELETE | `/v1/Bookings/{bookingId}` | Delete Task/Non-Task based booking |
| `put-v1-bookings-bookingid` | PUT | `/v1/Bookings/{bookingId}` | Update Task/NonTask based booking |
| `get-v1-jobcodes` | GET | `/v1/Jobcodes` | User can get List of available Job codes for Firm |
| `get-v1-bookings` | GET | `/v1/Bookings` | User can search for Bookings based on either TaskId or ResourceId for a specific date range using Start Date and End Date. The maximum date range allowed is 90 days. |

## Workflow Task Services (`workflow-task`)

Workflow tasks: search, create, update and move them, with their sign-offs, checklists, deliverables, extensions, issue points, time and linked documents.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `checklistactualtime` | POST | `/{taskId}/checklist/{checklistId}/actualtime` | API endpoint to update Checklist Actual time |
| `checklistbudgettime` | POST | `/{taskId}/checklist/{checklistId}/budgettime` | API endpoint to update Checklist Budget time |
| `e-file` | PUT | `/{taskId}/deliverable/eFile/{eFileId}` | API endpoint to update Task eFiling record |
| `put-taskid-signoff-signoffid` | PUT | `/{taskId}/signoff/{signOffId}` | Api for updating task signoff |
| `post-searchtaskbystatus` | POST | `/SearchTaskByStatus` | Api gets the task's information, based on the task status movement. |
| `post-taskid-extension` | POST | `/{taskId}/extension` | API to create an extension for a task |
| `add-task` | POST | `/` | Api to create Task |
| `delete-taskid-staffassignment-roleid` | DELETE | `/{taskId}/staffAssignment/{roleId}` | API to Delete staff assignment for the Role of task by using task id |
| `task-v21-advanced-search` | POST | `/v2.1/Task/search/advanced` | API to do advance search on task(s) with multiple filters and combinations returns task information along with externalid for each item in the result. |
| `get-taskid-statuslist` | GET | `/{taskId}/statuslist` | Api to fetch status details on the task movement. |
| `get-taskid-assembly` | GET | `/{taskId}/assembly` | API to fetch task assembly for a particular task by using task id |
| `get-v21-task-deliverables` | GET | `/v2.1/Task/{taskId}/deliverables` | API to fetch task deliverables (v2.1) for a particular task by using task id. Includes FormFilingCode, FormFilingId, and isDeleted. |
| `get-task-deliverables` | GET | `/{taskId}/deliverables` | API to fetch task deliverables for a particular task by using task id |
| `get-task` | GET | `/{taskId}` | API to fetch task details by using internal task id. It is an enhanced version which supports inclusion of custom fields and external ID |
| `get-v21-task` | GET | `/v2.1/Task/{taskId}` | API to fetch task details by using task id along with Budget Method. |
| `get-v3-task-details` | GET | `/v3/Task/{taskId}` | API to fetch task details by using task id. |
| `get-taskid-deliverable-efile` | GET | `/{taskId}/deliverable/eFile` | API to fetch task eFiling detail for a particular task by using task id |
| `get-taskid-engagement` | GET | `/{taskId}/engagement` | API to fetch task engagements detail for a particular task by using task id |
| `get-taskid-shipping` | GET | `/{taskId}/shipping` | API to fetch task shipping detail for a particular task by using task id |
| `get-taskid-signoff` | GET | `/{taskId}/signoff` | API to fetch task signoff detail for a particular task by using task id |
| `get-task-extension` | GET | `/{taskId}/extension` | API to get extensions by using task Id |
| `get-v21-task-extension` | GET | `/v2.1/Task/{taskId}/extension` | API to get extensions by using task Id |
| `post-taskid-searchtaskbymovingstatus` | POST | `/{taskId}/SearchTaskByMovingStatus` | Api to get task's status history. |
| `move-task` | POST | `/MoveTask/{taskId}` | API to move task |
| `post-search` | POST | `/search` | API to search task(s) |
| `post-v2-1-task-search` | POST | `/v2.1/Task/search` | API to search task(s) |
| `task-search-v2-2` | POST | `/v2.2/Task/search` | API to search task(s) |
| `update-task` | PUT | `/{taskId}` | API to update task |
| `add-checklist` | POST | `/{taskId}/checklist` | Create checklist for certain Task |
| `add-issuepoint` | POST | `/{taskId}/issuepoints` | Create Issue Point for certain Task |
| `addv21-issuepoint` | POST | `/v2.1/Task/{taskId}/issuepoints` | Create Issue Point for certain Task |
| `get-taskid-staffbudget` | GET | `/{taskId}/staffBudget` | get all the staff budget details by task id |
| `get-v2-1-task-taskid-checklist` | GET | `/v2.1/Task/{taskId}/checklist` | Get collection of checklist along with Budget for certain Task |
| `get-check-list-collection-for-task` | GET | `/{taskId}/checklist` | Get collection of checklist for certain Task |
| `get-document-collection-for-task` | GET | `/{taskId}/documentlink` | Get collection of linked documents for certain task |
| `get-issuepoint-collection-for-task` | GET | `/{taskId}/issuepoints` | Get collection of message/issuepoint for certain Task |
| `getv21-issuepoint-collection-for-task` | GET | `/v2.1/Task/{taskId}/issuepoints` | Get collection of message/issuepoint for certain Task |
| `get-check-list-for-task` | GET | `/{taskId}/checklist/{checklistId}` | Get single checklist for certain Task |
| `get-single-task-document` | GET | `/{taskId}/documentlink/{documentId}` | Get single linked document for certain task |
| `get-issuepoint-for-task` | GET | `/{taskId}/issuepoints/{pointsId}` | Get single message/issuepoint for certain Task |
| `getv21-issuepoint-for-task` | GET | `/v2.1/Task/{taskId}/issuepoints/{pointsId}` | Get single message/issuepoint for certain Task |
| `add-task-document` | POST | `/{taskId}/documentlink` | Link document for existing task |
| `delete-task-deliverable` | DELETE | `/{taskId}/deliverables/{deliverableId}` | Soft delete deliverable for existing task |
| `create-task-deliverable` | POST | `/{taskId}/deliverable/create` | DEPRECATED: create task deliverable; use the latest version of this API |
| `post-search-advanced` | POST | `/search/advanced` | DEPRECATED: advanced task search; use the latest version of this API |
| `put-movetask-taskid` | PUT | `/MoveTask/{taskId}` | DEPRECATED: move task; use the latest version of this API |
| `put-taskid-actualtime` | PUT | `/{taskId}/actualtime` | DEPRECATED: update actual time; use the latest version of this API |
| `put-taskid-budgettime` | PUT | `/{taskId}/budgettime` | DEPRECATED: update budget time; use the latest version of this API |
| `create-all-deliverable` | POST | `/{taskId}/deliverables` | Unified endpoint for creating a deliverable on a task. |
| `post-taskid-actualtime` | POST | `/{taskId}/actualtime` | Update Actual time for existing task |
| `put-taskid-actualtime-role` | PUT | `/{taskId}/actualtime/{role}` | Update Actual time for existing task |
| `post-taskid-budgettime` | POST | `/{taskId}/budgettime` | Update Budget time for existing task |
| `put-taskid-budgettime-role` | PUT | `/{taskId}/budgettime/{role}` | Update Budget time for existing task |
| `patchchecklist` | PATCH | `/{taskId}/checklist/{checklistId}` | Update checklist for certain Task |
| `patch-task-extension` | PATCH | `/{taskId}/extension/{extensionId}` | Update extension for certain Task |
| `update-issuepoint` | PATCH | `/{taskId}/issuepoints/{pointsId}` | Update Issue Point for certain Task |
| `updatev21-issuepoint` | PATCH | `/v2.1/Task/{taskId}/issuepoints/{pointsId}` | Update Issue Point for certain Task |

## Workstream Projects (`workstream`)

Workstream projects: a client's or the signed-in staff member's open projects, project detail, and project status updates.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-open-projects-for-client` | POST | `/v1.0/WorkStream/GetOpenProjectsForClient` | Get Open Projects For Client |
| `get-open-projects-for-logged-in-staff` | POST | `/v1.0/WorkStream/GetOpenProjectsForLoggedInStaff` | Get Open Projects For Logged In Staff |
| `get-project-status-details` | GET | `/v1.0/WorkStream/GetProjectStatusLookUp/{PROJECTGUID}` | Get project status details |
| `get-workflow-projects-for-client` | POST | `/v1.0/WorkStream/GetWorkflowProjectsForClient` | Get workflow Projects For Client |
| `retrieves-project-workstream-detail` | POST | `/v1.0/WorkStream/RetrieveProjectWorkstreamDetail` | Retrieves Project Workstream Detail |
| `update-project-status` | POST | `/v1.0/WorkStream/UpdateProjectStatus/{PROJECTGUID}/{PROJECTSTATUSGUID}` | Update project status |

# Unlisted APIs

## BBT PCSTool Prod (`bbt-pcs-tool`)

Return transfer and backup/restore tooling (PCS tool): transfer requests, mapping templates and workflow status.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `post-column-filter-data-pcs` | POST | `/ColumnFilterDataPCS` | post ColumnFilterDataPCS |
| `put-feature-configuration-feature-key` | PUT | `/FeatureConfiguration/{featureKey}` | put FeatureConfiguration featureKey |
| `put-feature-toggle-feature-key` | PUT | `/FeatureToggle/{featureKey}` | put FeatureToggle featureKey |
| `post-filter-quick-search-pcs` | POST | `/Filter/QuickSearchPCS` | post Filter QuickSearchPCS |
| `post-filter-pcs` | POST | `/FilterPCS` | post FilterPCS |
| `post-firm-login-exchange-auth-code` | POST | `/FirmLogin/ExchangeAuthCode` | post FirmLogin ExchangeAuthCode |
| `post-firm-login-login-and-get-token` | POST | `/FirmLogin/LoginAndGetToken` | post FirmLogin LoginAndGetToken |
| `post-firm-login-refresh-access-token` | POST | `/FirmLogin/RefreshAccessToken` | post FirmLogin RefreshAccessToken |
| `get-health-check` | GET | `/HealthCheck` | get HealthCheck |
| `get-health-check-sql` | GET | `/HealthCheck/sql` | get HealthCheck sql |
| `get-health-check-storage` | GET | `/HealthCheck/storage` | get HealthCheck storage |
| `get-health-check-temporal` | GET | `/HealthCheck/temporal` | get HealthCheck temporal |
| `get-health-check-wcf` | GET | `/HealthCheck/wcf` | get HealthCheck wcf |
| `get-health-check-wcf-pod` | GET | `/HealthCheck/wcf/pod` | get HealthCheck wcf pod |
| `get-pcs-restore-return-options-get-all-office-and-business-unit-list-for-client` | GET | `/PcsRestoreReturnOptions/GetAllOfficeAndBusinessUnitListForClient` | get PcsRestoreReturnOptions GetAllOfficeAndBusinessUnitListForClient |
| `post-pcs-restore-return-options-get-column-filter-data` | POST | `/PcsRestoreReturnOptions/GetColumnFilterData` | post PcsRestoreReturnOptions GetColumnFilterData |
| `get-pcs-restore-return-options-get-return-group-list` | GET | `/PcsRestoreReturnOptions/GetReturnGroupList` | get PcsRestoreReturnOptions GetReturnGroupList |
| `post-transfer-backup-restore-tax-returns` | POST | `/Transfer/BackupRestoreTaxReturns` | post Transfer BackupRestoreTaxReturns |
| `post-transfer-cancel-transfer-request-id` | POST | `/Transfer/CancelTransfer/{requestId}` | post Transfer CancelTransfer requestId |
| `post-transfer-cancel-workflow-workflow-id` | POST | `/Transfer/CancelWorkflow/{workflowId}` | post Transfer CancelWorkflow workflowId |
| `post-transfer-create-transfer-request` | POST | `/Transfer/CreateTransferRequest` | post Transfer CreateTransferRequest |
| `delete-transfer-delete-mapping-decision-template-template-id` | DELETE | `/Transfer/DeleteMappingDecisionTemplate/{templateId}` | delete Transfer DeleteMappingDecisionTemplate templateId |
| `delete-transfer-delete-transfer-request-request-id` | DELETE | `/Transfer/DeleteTransferRequest/{requestId}` | delete Transfer DeleteTransferRequest requestId |
| `get-transfer-download-mapping-decision-template-format` | GET | `/Transfer/DownloadMappingDecisionTemplateFormat` | get Transfer DownloadMappingDecisionTemplateFormat |
| `get-transfer-export-mapping-decision-template-template-id` | GET | `/Transfer/ExportMappingDecisionTemplate/{templateId}` | get Transfer ExportMappingDecisionTemplate templateId |
| `get-transfer-get-default-mapping-decision-template-request-id` | GET | `/Transfer/GetDefaultMappingDecisionTemplate/{requestId}` | get Transfer GetDefaultMappingDecisionTemplate requestId |
| `get-transfer-get-mapping-decision-template-feature-status` | GET | `/Transfer/GetMappingDecisionTemplateFeatureStatus` | get Transfer GetMappingDecisionTemplateFeatureStatus |
| `get-transfer-get-mapping-decision-templates` | GET | `/Transfer/GetMappingDecisionTemplates` | get Transfer GetMappingDecisionTemplates |
| `get-transfer-get-return-detail-mappings-request-id` | GET | `/Transfer/GetReturnDetailMappings/{requestId}` | get Transfer GetReturnDetailMappings requestId |
| `post-transfer-get-returns-for-transfer` | POST | `/Transfer/GetReturnsForTransfer` | post Transfer GetReturnsForTransfer |
| `get-transfer-get-transfer-progress-request-id` | GET | `/Transfer/GetTransferProgress/{requestId}` | get Transfer GetTransferProgress requestId |
| `get-transfer-get-transfer-request-request-id` | GET | `/Transfer/GetTransferRequest/{requestId}` | get Transfer GetTransferRequest requestId |
| `get-transfer-get-transfer-requests` | GET | `/Transfer/GetTransferRequests` | get Transfer GetTransferRequests |
| `get-transfer-get-workflow-report-workflow-id` | GET | `/Transfer/GetWorkflowReport/{workflowId}` | get Transfer GetWorkflowReport workflowId |
| `get-transfer-get-workflow-return-details-workflow-id` | GET | `/Transfer/GetWorkflowReturnDetails/{workflowId}` | get Transfer GetWorkflowReturnDetails workflowId |
| `get-transfer-get-workflow-status-workflow-id` | GET | `/Transfer/GetWorkflowStatus/{workflowId}` | get Transfer GetWorkflowStatus workflowId |
| `post-transfer-import-mapping-decision-template` | POST | `/Transfer/ImportMappingDecisionTemplate` | post Transfer ImportMappingDecisionTemplate |
| `post-transfer-refresh-workflow-tokens-workflow-id` | POST | `/Transfer/RefreshWorkflowTokens/{workflowId}` | post Transfer RefreshWorkflowTokens workflowId |
| `post-transfer-save-mapping-decision-template` | POST | `/Transfer/SaveMappingDecisionTemplate` | post Transfer SaveMappingDecisionTemplate |
| `post-transfer-save-return-detail-mappings` | POST | `/Transfer/SaveReturnDetailMappings` | post Transfer SaveReturnDetailMappings |
| `post-transfer-start-backup-restore` | POST | `/Transfer/StartBackupRestore` | post Transfer StartBackupRestore |
| `post-transfer-start-backup-restore-workflow` | POST | `/Transfer/StartBackupRestoreWorkflow` | post Transfer StartBackupRestoreWorkflow |
| `post-transfer-start-transfer-request-id` | POST | `/Transfer/StartTransfer/{requestId}` | post Transfer StartTransfer requestId |
| `post-transfer-start-transfer-with-returns` | POST | `/Transfer/StartTransferWithReturns` | post Transfer StartTransferWithReturns |

## BBT Return Dashboard (`bbt-return-dashboard`)

Return dashboard back end: e-file status, diagnostics, return details and dashboard settings.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `put-account-licenses` | PUT | `/AccountLicenses` | put AccountLicenses |
| `get-details` | GET | `/Details` | get Details |
| `get-diagnostics` | GET | `/Diagnostics` | get Diagnostics |
| `get-elf-reject-status` | GET | `/ElfRejectStatus` | get ElfRejectStatus |
| `get-elf-status` | GET | `/ElfStatus` | get ElfStatus |
| `put-feature-manager-settings` | PUT | `/FeatureManagerSettings` | put FeatureManagerSettings |
| `get-firm-config` | GET | `/FirmConfig` | get FirmConfig |
| `get-health` | GET | `/Health` | get Health |
| `post-overview-records-per-page` | POST | `/OverviewRecordsPerPage` | post OverviewRecordsPerPage |
| `put-return-dashboard-data` | PUT | `/ReturnDashboardData` | put ReturnDashboardData |
| `get-test` | GET | `/Test` | get Test |

## BBT Return Manager (`bbt-return-manager`)

Return Manager back end: views, filters, templates, recycle bin, user options and client lookups.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-account-is-account-type-internal` | GET | `/Account/IsAccountTypeInternal` | get Account IsAccountTypeInternal |
| `post-backup-restore-verify-backup-file-password` | POST | `/BackupRestore/VerifyBackupFilePassword` | post BackupRestore VerifyBackupFilePassword |
| `post-client-info-check-if-client-exists` | POST | `/ClientInfo/CheckIfClientExists` | post ClientInfo CheckIfClientExists |
| `post-client-info-create-tax-client` | POST | `/ClientInfo/CreateTaxClient` | post ClientInfo CreateTaxClient |
| `get-client-info-get-all-office-and-business-unit-list-for-client` | GET | `/ClientInfo/GetAllOfficeAndBusinessUnitListForClient` | get ClientInfo GetAllOfficeAndBusinessUnitListForClient |
| `post-client-info-get-client-return-info` | POST | `/ClientInfo/GetClientReturnInfo` | post ClientInfo GetClientReturnInfo |
| `post-client-info-search-client-by-id-and-sub-id` | POST | `/ClientInfo/SearchClientByIdAndSubId` | post ClientInfo SearchClientByIdAndSubId |
| `post-client-info-search-client-by-id-or-name` | POST | `/ClientInfo/SearchClientByIdOrName` | post ClientInfo SearchClientByIdOrName |
| `post-client-info-validate-client-password` | POST | `/ClientInfo/ValidateClientPassword` | post ClientInfo ValidateClientPassword |
| `get-column-all-columns` | GET | `/Column/AllColumns` | get Column AllColumns |
| `get-column-all-columns-template` | GET | `/Column/AllColumnsTemplate` | get Column AllColumnsTemplate |
| `put-common-account-licenses` | PUT | `/Common/AccountLicenses` | put Common AccountLicenses |
| `post-common-feature-manager-settings` | POST | `/Common/FeatureManagerSettings` | post Common FeatureManagerSettings |
| `get-common-get-chat-bot-session-id` | GET | `/Common/GetChatBotSessionId` | get Common GetChatBotSessionId |
| `post-common-save-return-history` | POST | `/Common/SaveReturnHistory` | post Common SaveReturnHistory |
| `put-common-user-product-licenses` | PUT | `/Common/UserProductLicenses` | put Common UserProductLicenses |
| `get-data-dictionary-module-name` | GET | `/DataDictionary/{moduleName}` | get DataDictionary moduleName |
| `get-electronic-files-check-if-any-returns-uploaded` | GET | `/ElectronicFiles/CheckIfAnyReturnsUploaded` | get ElectronicFiles CheckIfAnyReturnsUploaded |
| `get-firm-configuration-data-get-firm-defaults` | GET | `/FirmConfigurationData/GetFirmDefaults` | get FirmConfigurationData GetFirmDefaults |
| `get-firm-configuration-data-return-status-types` | GET | `/FirmConfigurationData/ReturnStatusTypes` | get FirmConfigurationData ReturnStatusTypes |
| `get-health` | GET | `/Health` | get Health |
| `post-new-return-get-new-return-version` | POST | `/NewReturn/GetNewReturnVersion` | post NewReturn GetNewReturnVersion |
| `post-open-return-open-return-details` | POST | `/OpenReturn/OpenReturnDetails` | post OpenReturn OpenReturnDetails |
| `post-open-return-recover-return-file` | POST | `/OpenReturn/RecoverReturnFile` | post OpenReturn RecoverReturnFile |
| `post-open-return-return-details-with-lease-info` | POST | `/OpenReturn/ReturnDetailsWithLeaseInfo` | post OpenReturn ReturnDetailsWithLeaseInfo |
| `post-open-return-set-or-clear-prohibit-changes-for-tax-return` | POST | `/OpenReturn/SetOrClearProhibitChangesForTaxReturn` | post OpenReturn SetOrClearProhibitChangesForTaxReturn |
| `post-open-return-unlock-return-in-use-and-update-history` | POST | `/OpenReturn/UnlockReturnInUseAndUpdateHistory` | post OpenReturn UnlockReturnInUseAndUpdateHistory |
| `post-permission-populate-user-permission-cache` | POST | `/Permission/PopulateUserPermissionCache` | post Permission PopulateUserPermissionCache |
| `get-permission-validate-all-permissions` | GET | `/Permission/ValidateAllPermissions` | get Permission ValidateAllPermissions |
| `put-permission-validate-roll-forward-return-permission` | PUT | `/Permission/ValidateRollForwardReturnPermission` | put Permission ValidateRollForwardReturnPermission |
| `get-recycle-bin-check-recycle-bin-permission` | GET | `/RecycleBin/CheckRecycleBinPermission` | get RecycleBin CheckRecycleBinPermission |
| `put-recycle-bin-deleted-returns` | PUT | `/RecycleBin/DeletedReturns` | put RecycleBin DeletedReturns |
| `put-recycle-bin-deleted-templates` | PUT | `/RecycleBin/DeletedTemplates` | put RecycleBin DeletedTemplates |
| `post-recycle-bin-restore-deleted-item` | POST | `/RecycleBin/RestoreDeletedItem` | post RecycleBin RestoreDeletedItem |
| `post-recycle-bin-restore-deleted-template` | POST | `/RecycleBin/RestoreDeletedTemplate` | post RecycleBin RestoreDeletedTemplate |
| `get-return-configuration-get-all-configurationsets` | GET | `/ReturnConfiguration/GetAllConfigurationsets` | get ReturnConfiguration GetAllConfigurationsets |
| `post-return-details-details` | POST | `/ReturnDetails/Details` | post ReturnDetails Details |
| `get-return-details-force-close-axcess-return` | GET | `/ReturnDetails/ForceCloseAxcessReturn` | get ReturnDetails ForceCloseAxcessReturn |
| `get-return-details-get-return-history` | GET | `/ReturnDetails/GetReturnHistory` | get ReturnDetails GetReturnHistory |
| `get-return-details-open-return-and-get-ras-session-token` | GET | `/ReturnDetails/OpenReturnAndGetRASSessionToken` | get ReturnDetails OpenReturnAndGetRASSessionToken |
| `get-return-group-get-return-group-list` | GET | `/ReturnGroup/GetReturnGroupList` | get ReturnGroup GetReturnGroupList |
| `get-return-template-check-if-template-deleted` | GET | `/ReturnTemplate/CheckIfTemplateDeleted` | get ReturnTemplate CheckIfTemplateDeleted |
| `post-return-template-get-all-matching-return-templates` | POST | `/ReturnTemplate/GetAllMatchingReturnTemplates` | post ReturnTemplate GetAllMatchingReturnTemplates |
| `post-return-template-unlock-tax-return-template` | POST | `/ReturnTemplate/UnlockTaxReturnTemplate` | post ReturnTemplate UnlockTaxReturnTemplate |
| `post-return-template-update-return-template` | POST | `/ReturnTemplate/UpdateReturnTemplate` | post ReturnTemplate UpdateReturnTemplate |
| `get-tax-user-options` | GET | `/TaxUserOptions` | get TaxUserOptions |
| `get-tax-user-options-get-return-manager-custom-toolbar-settings` | GET | `/TaxUserOptions/GetReturnManagerCustomToolbarSettings` | get TaxUserOptions GetReturnManagerCustomToolbarSettings |
| `get-tax-user-options-quick-search-filter-settings` | GET | `/TaxUserOptions/QuickSearchFilterSettings` | get TaxUserOptions QuickSearchFilterSettings |
| `get-tax-user-options-return-manager-settings` | GET | `/TaxUserOptions/ReturnManagerSettings` | get TaxUserOptions ReturnManagerSettings |
| `put-tax-user-options-return-manager-settings` | PUT | `/TaxUserOptions/ReturnManagerSettings` | put TaxUserOptions ReturnManagerSettings |
| `get-tax-user-options-thin-client-options` | GET | `/TaxUserOptions/ThinClientOptions` | get TaxUserOptions ThinClientOptions |
| `patch-tax-user-options-update-forms-in-return-tax-user-option` | PATCH | `/TaxUserOptions/UpdateFormsInReturnTaxUserOption` | patch TaxUserOptions UpdateFormsInReturnTaxUserOption |
| `put-tax-user-options-update-open-return-settings` | PUT | `/TaxUserOptions/UpdateOpenReturnSettings` | put TaxUserOptions UpdateOpenReturnSettings |
| `patch-tax-user-options-update-page-size` | PATCH | `/TaxUserOptions/UpdatePageSize` | patch TaxUserOptions UpdatePageSize |
| `post-tax-user-options-update-quick-search-filter-settings` | POST | `/TaxUserOptions/UpdateQuickSearchFilterSettings` | post TaxUserOptions UpdateQuickSearchFilterSettings |
| `put-tax-user-options-update-recycle-bin-sort-setting` | PUT | `/TaxUserOptions/UpdateRecycleBinSortSetting` | put TaxUserOptions UpdateRecycleBinSortSetting |
| `put-tax-user-options-update-return-manager-custom-toolbar-setting` | PUT | `/TaxUserOptions/UpdateReturnManagerCustomToolbarSetting` | put TaxUserOptions UpdateReturnManagerCustomToolbarSetting |
| `put-tax-user-options-update-return-manager-last-viewed-view` | PUT | `/TaxUserOptions/UpdateReturnManagerLastViewedView` | put TaxUserOptions UpdateReturnManagerLastViewedView |
| `put-tax-user-options-update-return-manager-page-zoom-setting` | PUT | `/TaxUserOptions/UpdateReturnManagerPageZoomSetting` | put TaxUserOptions UpdateReturnManagerPageZoomSetting |
| `put-tax-user-options-update-template-view-settings` | PUT | `/TaxUserOptions/UpdateTemplateViewSettings` | put TaxUserOptions UpdateTemplateViewSettings |
| `put-tax-user-options-update-view-settings` | PUT | `/TaxUserOptions/UpdateViewSettings` | put TaxUserOptions UpdateViewSettings |
| `post-tax-view-bulk-update-return-descriptions` | POST | `/TaxView/BulkUpdateReturnDescriptions` | post TaxView BulkUpdateReturnDescriptions |
| `post-tax-view-filter` | POST | `/TaxView/Filter` | post TaxView Filter |
| `post-tax-view-filter-quick-search` | POST | `/TaxView/Filter/QuickSearch` | post TaxView Filter QuickSearch |
| `get-tax-view-get-license-years` | GET | `/TaxView/GetLicenseYears` | get TaxView GetLicenseYears |
| `post-tax-view-get-template-data` | POST | `/TaxView/GetTemplateData` | post TaxView GetTemplateData |
| `post-tax-view-show-permission-message` | POST | `/TaxView/ShowPermissionMessage` | post TaxView ShowPermissionMessage |
| `post-tax-view-update-multiple-return` | POST | `/TaxView/UpdateMultipleReturn` | post TaxView UpdateMultipleReturn |
| `get-user-view-view-guid-setting-is-mr-uview-is-recycle-bin` | GET | `/UserView/{viewGuid}/Setting/{isMRUview}/{isRecycleBin}` | get UserView viewGuid Setting isMRUview isRecycleBin |
| `get-user-view-all-rollover-year` | GET | `/UserView/All/{rolloverYear}` | get UserView All rolloverYear |
| `get-user-view-all-settings` | GET | `/UserView/All/Settings` | get UserView All Settings |
| `get-user-view-all-templates-rollover-year` | GET | `/UserView/AllTemplates/{rolloverYear}` | get UserView AllTemplates rolloverYear |
| `post-user-view-column-filter-data` | POST | `/UserView/ColumnFilterData` | post UserView ColumnFilterData |
| `post-user-view-create-view` | POST | `/UserView/CreateView` | post UserView CreateView |
| `post-user-view-delete-view` | POST | `/UserView/DeleteView` | post UserView DeleteView |
| `get-user-view-filter-view-guid` | GET | `/UserView/Filter/{viewGuid}` | get UserView Filter viewGuid |
| `get-user-view-logged-in-user-details` | GET | `/UserView/LoggedInUserDetails` | get UserView LoggedInUserDetails |
| `get-user-view-module-module-name` | GET | `/UserView/Module/{moduleName}` | get UserView Module moduleName |
| `post-user-view-query-from-view-data` | POST | `/UserView/QueryFromViewData` | post UserView QueryFromViewData |
| `post-user-view-rename-view` | POST | `/UserView/RenameView` | post UserView RenameView |
| `get-user-view-staff-staff-guid` | GET | `/UserView/Staff/{staffGuid}` | get UserView Staff staffGuid |
| `get-user-view-templates-view-guid-setting-is-mr-uview-is-recycle-bin` | GET | `/UserView/Templates/{viewGuid}/Setting/{isMRUview}/{isRecycleBin}` | get UserView Templates viewGuid Setting isMRUview isRecycleBin |
| `put-working-project-suite-project-and-work-product-status` | PUT | `/WorkingProjectSuite/ProjectAndWorkProductStatus` | put WorkingProjectSuite ProjectAndWorkProductStatus |

## BBT TaxPrep (`bbt-tax-prep`)

Tax Prep back end: open, validate and update returns, tax authorizations and user options.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-account-is-account-type-internal` | GET | `/Account/IsAccountTypeInternal` | get Account IsAccountTypeInternal |
| `post-client-info-check-multiple-return-open-for-client` | POST | `/ClientInfo/CheckMultipleReturnOpenForClient` | post ClientInfo CheckMultipleReturnOpenForClient |
| `post-client-info-encrypt-and-save-client-password-with-history` | POST | `/ClientInfo/EncryptAndSaveClientPasswordWithHistory` | post ClientInfo EncryptAndSaveClientPasswordWithHistory |
| `post-client-info-get-client-return-info` | POST | `/ClientInfo/GetClientReturnInfo` | post ClientInfo GetClientReturnInfo |
| `post-client-info-validate-client-password` | POST | `/ClientInfo/ValidateClientPassword` | post ClientInfo ValidateClientPassword |
| `post-common-feature-manager-settings` | POST | `/Common/FeatureManagerSettings` | post Common FeatureManagerSettings |
| `get-common-get-chat-bot-session-id` | GET | `/Common/GetChatBotSessionId` | get Common GetChatBotSessionId |
| `post-common-save-return-history` | POST | `/Common/SaveReturnHistory` | post Common SaveReturnHistory |
| `get-health` | GET | `/Health` | get Health |
| `post-new-return-get-new-return-version` | POST | `/NewReturn/GetNewReturnVersion` | post NewReturn GetNewReturnVersion |
| `post-open-return-open-return-details` | POST | `/OpenReturn/OpenReturnDetails` | post OpenReturn OpenReturnDetails |
| `post-open-return-recover-return-file` | POST | `/OpenReturn/RecoverReturnFile` | post OpenReturn RecoverReturnFile |
| `post-open-return-return-details-with-lease-info` | POST | `/OpenReturn/ReturnDetailsWithLeaseInfo` | post OpenReturn ReturnDetailsWithLeaseInfo |
| `post-open-return-set-or-clear-prohibit-changes-for-tax-return` | POST | `/OpenReturn/SetOrClearProhibitChangesForTaxReturn` | post OpenReturn SetOrClearProhibitChangesForTaxReturn |
| `post-open-return-unlock-return-in-use-and-update-history` | POST | `/OpenReturn/UnlockReturnInUseAndUpdateHistory` | post OpenReturn UnlockReturnInUseAndUpdateHistory |
| `put-open-return-validate-return` | PUT | `/OpenReturn/ValidateReturn` | put OpenReturn ValidateReturn |
| `get-permission-check-calc-permission-return-guid` | GET | `/Permission/CheckCalcPermission/{returnGuid}` | get Permission CheckCalcPermission returnGuid |
| `get-permission-validate-all-permissions` | GET | `/Permission/ValidateAllPermissions` | get Permission ValidateAllPermissions |
| `get-return-details-get-return` | GET | `/ReturnDetails/GetReturn` | get ReturnDetails GetReturn |
| `get-return-details-get-return-history` | GET | `/ReturnDetails/GetReturnHistory` | get ReturnDetails GetReturnHistory |
| `get-return-details-get-return-in-use-list` | GET | `/ReturnDetails/GetReturnInUseList` | get ReturnDetails GetReturnInUseList |
| `post-return-details-update-return` | POST | `/ReturnDetails/UpdateReturn` | post ReturnDetails UpdateReturn |
| `get-tax-authorization-get-tax-authorization` | GET | `/TaxAuthorization/GetTaxAuthorization` | get TaxAuthorization GetTaxAuthorization |
| `post-tax-authorization-save-tax-authorization` | POST | `/TaxAuthorization/SaveTaxAuthorization` | post TaxAuthorization SaveTaxAuthorization |
| `get-tax-user-options` | GET | `/TaxUserOptions` | get TaxUserOptions |
| `get-tax-user-options-get-tax-prep-custom-toolbar-settings` | GET | `/TaxUserOptions/GetTaxPrepCustomToolbarSettings` | get TaxUserOptions GetTaxPrepCustomToolbarSettings |
| `patch-tax-user-options-update-forms-in-return-tax-user-option` | PATCH | `/TaxUserOptions/UpdateFormsInReturnTaxUserOption` | patch TaxUserOptions UpdateFormsInReturnTaxUserOption |
| `put-tax-user-options-update-open-return-settings` | PUT | `/TaxUserOptions/UpdateOpenReturnSettings` | put TaxUserOptions UpdateOpenReturnSettings |
| `put-tax-user-options-update-tax-prep-custom-toolbar-setting` | PUT | `/TaxUserOptions/UpdateTaxPrepCustomToolbarSetting` | put TaxUserOptions UpdateTaxPrepCustomToolbarSetting |
| `post-tax-view-filter` | POST | `/TaxView/Filter` | post TaxView Filter |
| `get-user-firm-logged-in-user-details` | GET | `/UserFirm/LoggedInUserDetails` | get UserFirm LoggedInUserDetails |

## CCHIQ Web API v1.0 (`iq-event-manager`)

iQ event manager web API: events, affected clients, letters, advisor dashboard, saved views and settings.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `action-taken-get` | GET | `/Clients/ActionTaken/{clientGuid}/{elpId}/{messageType}` | ActionTaken_Get |
| `action-taken-post` | POST | `/Clients/DeleteActionTaken` | ActionTaken_Post |
| `advisor-dashboard-advisory-completion-by-month-post` | POST | `/AdvisorDashboard/advisorycompletionbymonth` | AdvisorDashboard_AdvisoryCompletionByMonth_Post |
| `advisor-dashboard-advisory-suggestions-get` | GET | `/AdvisorDashboard/advisorysuggestions?clientGuid={clientGuid}` | AdvisorDashboard_AdvisorySuggestions_Get |
| `advisor-dashboard-high-impact-score-get` | GET | `/AdvisorDashboard/highimpactscore` | AdvisorDashboard_HighImpactScore_Get |
| `advisor-dashboard-in-progress-events-post` | POST | `/AdvisorDashboard/inprogressevents` | AdvisorDashboard_InProgressEvents_Post |
| `advisor-dashboard-recommendation-summary-get` | GET | `/AdvisorDashboard/recommendationsummary?clientGuid={clientGuid}` | AdvisorDashboard_RecommendationSummary_Get |
| `advisor-dashboard-status-counts-get` | GET | `/AdvisorDashboard/statuscounts` | AdvisorDashboard_StatusCounts_Get |
| `change-log-check-changelog-status` | GET | `/ChangeLog/hasNewItems` | ChangeLog_CheckChangelogStatus |
| `change-log-get-change-logs` | GET | `/ChangeLog` | ChangeLog_GetChangeLogs |
| `change-log-get-change-logs-unlicensed` | GET | `/ChangeLog/getChangeLogsUnlicensed` | ChangeLog_GetChangeLogsUnlicensed |
| `client-dashboard-post` | POST | `/ClientEvents/{clientGuid}` | ClientDashboard_Post |
| `client-impact-score-attribute-get` | GET | `/ClientImpactScoreAttribute/{clientGUID}` | ClientImpactScoreAttribute_Get |
| `client-impact-score-attribute-post` | POST | `/ClientImpactScoreAttribute` | ClientImpactScoreAttribute_Post |
| `client-impact-score-attribute-put` | PUT | `/ClientImpactScoreAttribute/{id}` | ClientImpactScoreAttribute_Put |
| `client-letter-get` | GET | `/Clients/ClientLetter/{elpId}` | ClientLetter_Get |
| `clients-export` | POST | `/Clients/export` | Clients_Export |
| `clients-post` | POST | `/Clients` | Clients_Post |
| `settings-create-default-view` | PUT | `/settings/CreateDefaultView` | Creates a view with default settings. |
| `criteria-column-get-criteria-column` | GET | `/CriteriaColumn/{id}` | CriteriaColumn_GetCriteriaColumn |
| `settings-delete-saved-view` | PUT | `/settings/DeleteSavedView` | Delete a view. |
| `trusted-advisor-delete` | DELETE | `/TrustedAdvisor/{taxReturnId}` | Endpoint to delete Trusted Advisor for a return. |
| `trusted-advisor-get` | GET | `/TrustedAdvisor/taskflowworkstream/{taxReturnId}` | Endpoint to get TaskflowWorkstream by taxreturnId. |
| `auth-gettoken` | POST | `/Auth/GetToken` | Endpoint to get token. |
| `trusted-advisor-mark-advisory-service-to-na` | PATCH | `/TrustedAdvisor/markadvisoryservicetona/{taxReturnId}` | Endpoint to mark Trusted Advisory Service to NA. |
| `auth-refresh-token` | POST | `/Auth/RefreshToken` | Endpoint to refresh token. |
| `messaging-send-email` | POST | `/Messaging/SendEmail` | Endpoint to send emails to the CCHIQ clients. |
| `messaging-send-email-pdf` | POST | `/Messaging/SendEmail/Pdf` | Endpoint to send emails with pdf to the CCHIQ clients. |
| `trusted-advisor-create` | POST | `/TrustedAdvisor` | Endpoint to Start Trusted Advisor for a return. |
| `trusted-advisor-un-mark-advisory-service` | PATCH | `/TrustedAdvisor/unmarkadvisoryservice/{taxReturnId}` | Endpoint to unmark trusted avisory service from NA to Not Started. |
| `events-get-all-events` | GET | `/Events` | Events_GetAllEvents |
| `events-get-clients-count` | POST | `/Events/{id}/count` | Events_GetClientsCount |
| `events-get-event` | GET | `/Events/{id}` | Events_GetEvent |
| `events-post` | POST | `/Events` | Events_Post |
| `events-query` | POST | `/Events/query` | Events_Query |
| `events-querybyreturnid` | POST | `/Events/Querybyreturnid` | Events_QueryByReturnID |
| `events-querybyreturnorclient` | POST | `/Events/QueryByReturnOrClient` | Events_QueryByReturnOrClient |
| `features-get` | GET | `/Features/{flagName}` | Features_Get |
| `filters-get` | GET | `/Filters` | Filters_Get |
| `get-healths` | GET | `/HealthCheck/{id}` | HealthCheck_CheckHealthServices |
| `get-health` | GET | `/HealthCheck` | HealthCheck_GetHealth |
| `impact-score-get-impact-score-form` | POST | `/ImpactScore/GetImpactScoreForm` | ImpactScore_GetImpactScoreForm |
| `impact-score-reset-impact-score-form` | POST | `/ImpactScore/ResetImpactScoreForm` | ImpactScore_ResetImpactScoreForm |
| `impact-score-save-impact-score-form` | POST | `/ImpactScore/SaveImpactScoreForm` | ImpactScore_SaveImpactScoreForm |
| `letters-customized-client-letter` | POST | `/Letters/CustomizedClientLetter` | Letters_CustomizedClientLetter |
| `letters-get-check-doc` | GET | `/Letters/checkdoc/{id}` | Letters_GetCheckDoc |
| `letters-get-letter-url` | GET | `/Letters/getletterurl/{letterId}` | Letters_GetLetterUrl |
| `letters-post` | POST | `/Letters` | Letters_Post |
| `my-client-events-exists` | POST | `/MyClients/CheckIfClientExists` | MyClientEvents_Exists |
| `my-client-events-get` | POST | `/MyClientEvents/getevents` | MyClientEvents_Get |
| `my-client-events-get-return-filter-lookup` | GET | `/MyClientEvents/getreturnfilter/{clientGuid}` | MyClientEvents_GetReturnFilterLookup |
| `my-clients-clientdetails` | GET | `/MyClients/clientdetails/{clientGuid}` | MyClients_Clientdetails |
| `my-clients-delete` | DELETE | `/MyClients/{clientGuid}` | MyClients_Delete |
| `my-clients-get-client-lookup-data` | POST | `/MyClients/GetClientLookupData` | MyClients_GetClientLookupData |
| `my-clients-get-my-client-by-user-guid` | POST | `/MyClients/GetMyClientByUserGuid` | MyClients_GetMyClientByUserGuid |
| `my-clients-save-my-client-data` | POST | `/MyClients/SaveMyClientData` | MyClients_SaveMyClientData |
| `office-get-office` | GET | `/Office` | Office_GetOffice |
| `pdfs-get-check-doc` | GET | `/Pdfs/checkdoc/{id}` | Pdfs_GetCheckDoc |
| `pdfs-post` | POST | `/Pdfs` | Pdfs_Post |
| `positions-delete-position` | POST | `/Positions/deleteposition` | Positions_DeletePosition |
| `positions-get-positions` | GET | `/Positions` | Positions_GetPositions |
| `positions-get-positions-by-firm` | GET | `/Positions/{firmGuid}` | Positions_GetPositionsByFirm |
| `positions-post` | POST | `/Positions` | Positions_Post |
| `settings-saved-views` | GET | `/settings/savedViews` | Return all the saved views by the user. |
| `settings-get-view-status-by-name` | GET | `/settings/getViewStatusByName/{viewName}` | Return information from a savedView item from CosmosDB collection. |
| `settings-active-view` | GET | `/settings/activeView` | Return the active view by the user. |
| `settings-set-as-an-active-view` | PUT | `/settings/SetAsAnActiveView` | Set a view as the active view. |
| `settings-get` | GET | `/settings` | Settings_Get |
| `settings-get-email-toogle` | GET | `/settings/emailToogle` | Settings_GetEmailToogle |
| `settings-put` | PUT | `/settings` | Settings_Put |
| `settings-save-view` | PUT | `/settings/saveView` | Settings_SaveView |
| `signers-get-signers` | GET | `/Signers` | Signers_GetSigners |
| `staff-assignments-delete-staff` | POST | `/StaffAssignments/deletestaff` | StaffAssignments_DeleteStaff |
| `staff-assignments-get-staff-assignments` | GET | `/StaffAssignments` | StaffAssignments_GetStaffAssignments |
| `staff-assignments-get-staff-by-firm` | GET | `/StaffAssignments/getstaffbyfirm/{firmGuid}` | StaffAssignments_GetStaffByFirm |
| `staff-assignments-post` | POST | `/StaffAssignments` | StaffAssignments_Post |
| `staff-assignments-search` | POST | `/StaffAssignments/search/{searchTerm}` | StaffAssignments_Search |
| `tax-years-get` | GET | `/taxyears` | TaxYears_Get |
| `teaser-event-get-elp` | GET | `/TeaserEvent` | Teaser_Event_Get_ELP |
| `teaser-get-event` | GET | `/TeaserEvent/{id}` | Teaser_GetEvent |
| `total-estimated-tax-savings-get` | GET | `/TaxSavings/totalestimatedtaxsavings` | TotalEstimatedTaxSavings_Get |
| `settings-update-toogle-settings` | PUT | `/settings/UpdateToogleSettings` | Update the property isEmailFilter equals to true for a given view. |
| `users-get-licenses` | GET | `/Users/canView` | Users_getLicenses |
| `users-get-user-info` | GET | `/Users` | Users_GetUserInfo |
| `user-saved-grid-view-delete` | DELETE | `/UserSavedGridView/{userSavedGridViewIntId}` | UserSavedGridView_Delete |
| `user-saved-grid-view-get` | GET | `/UserSavedGridView/views/{pageKey}` | UserSavedGridView_Get |
| `user-saved-grid-view-upsert` | POST | `/UserSavedGridView` | UserSavedGridView_upsert |

## iQ Internal API (`iq-internal`)

Internal variant of the iQ API, with TaskFlow operations added.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-a-list-of-affected-clients-for-an-event` | POST | `/Clients/query` | Get a list of affected clients for an Event |
| `get-a-list-of-el-ps` | POST | `/Elps/query` | Get a list of ELPs |
| `get-a-list-of-offices` | GET | `/Offices` | Get a list of Offices |
| `get-a-list-of-positions` | GET | `/Positions` | Get a list of positions |
| `get-a-list-of-signers` | GET | `/Signers` | Get a list of Signers |
| `get-a-list-of-staff-assignments` | GET | `/StaffAssignments` | Get a list of StaffAssignments |
| `get-details-for-an-elp` | GET | `/Elps/{elpId}` | Get details for an ELP |
| `get-details-of-a-position-based-on-the-position-id` | GET | `/Positions/{positionId}` | Get details of a position based on the position Id |
| `get-details-of-a-staff-assignment-based-on-the-staff-assignment-id` | GET | `/StaffAssignments/{staffAssignmentId}` | Get details of a staff assignment based on the staff assignment Id |
| `get-elp-sevents-for-certain-client` | POST | `/ClientElps/{clientGuid}` | Get elps/events for certain client |
| `get-number-of-affected-clients-for-an-event` | POST | `/Clients/count` | Get number of affected clients for an Event |
| `letters-post` | POST | `/Letters` | Letters_Post |
| `task-flow-get-client-by-client-guid` | GET | `/taskflow/getClientByReturnGuid/{returnGuid}` | TaskFlow_GetClientByClientGuid |
| `task-flow-get-tax-data` | POST | `/taskflow/gettaxdata/{workstreamInstanceId}` | TaskFlow_GetTaxData |
| `task-flow-update` | PUT | `/taskflow/workstream/{workstreamId}` | TaskFlow_Update |
| `task-flow-authorization-has-create-work-stream-permission` | GET | `/taskflowauthorization/package/{packageId}` | TaskFlowAuthorization_HasCreateWorkStreamPermission |
| `task-flow-authorization-has-view-or-delete-work-stream-permission` | GET | `/taskflowauthorization/workstream/{workstreamId}` | TaskFlowAuthorization_HasViewOrDeleteWorkStreamPermission |

## Licensing Service Api (`licensing`)

License service: products, firm entitlements and staff license seat assignments.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `assign-license-seat` | POST | `/license-seat-assignments` | Assign License Seat |
| `check-license-by-id` | GET | `/licenses/{id}` | Check License for Work Product |
| `get-current-firm-product-entitlements` | GET | `/current-firm/product-entitlements` | Get Current Firm Product Entitlements |
| `health-check` | GET | `/health` | Get Health |
| `get-license-seat-assignments-by-product` | GET | `/license-seat-assignments/{productCode}` | Get License Seat Assignments By Product |
| `get-staff-license-seat-assignments` | GET | `/staff/{staffGuid}/license-seat-assignments` | Get Staff License Seat Assignments |
| `get-products` | GET | `/licenses` | List of Active Work Products |
| `unassign-license-seat` | DELETE | `/license-seat-assignments/{productCode}/{staffGuid}` | Unassign License Seat |

## NextGen-data-access (`nextgen-data-access`)

Data-access enrollment: firm enrollment status and account lookup.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-firm-enrollment-status` | GET | `/api/v1/FirmDataAccess/GetFirmEnrollmentStatus` | FirmDataAccessControllerV1_Get |
| `insert-firm-enrollment-details` | POST | `/api/v1/FirmDataAccess/InsertFirmEnrollmentDetails` | FirmDataAccessControllerV1_Post |
| `ga-account` | GET | `/api/v1/GAAccount?accountNumber={accountNumber}` | GAAccountControllerV1_Get |

## PermissionsAdministration (`permissions`)

Permissions administration: applications, modules, permissions, roles, identity and resource groups, and access policies.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-access-client` | GET | `/AccessClient` | get AccessClient |
| `get-access-client-get-allowed-permissions` | GET | `/AccessClient/GetAllowedPermissions` | get AccessClient GetAllowedPermissions |
| `get-access-client-get-allowed-permissions-by-resource` | GET | `/AccessClient/GetAllowedPermissionsByResource` | get AccessClient GetAllowedPermissionsByResource |
| `delete-access-policy` | DELETE | `/AccessPolicy` | delete AccessPolicy |
| `get-access-policy` | GET | `/AccessPolicy` | get AccessPolicy |
| `post-access-policy` | POST | `/AccessPolicy` | post AccessPolicy |
| `put-access-policy` | PUT | `/AccessPolicy` | put AccessPolicy |
| `get-access-policy-access-policy-id` | GET | `/AccessPolicy/{AccessPolicyId}` | get AccessPolicy AccessPolicyId |
| `post-access-policy-disable-access-policy` | POST | `/AccessPolicy/DisableAccessPolicy` | post AccessPolicy DisableAccessPolicy |
| `post-access-policy-enable-access-policy` | POST | `/AccessPolicy/EnableAccessPolicy` | post AccessPolicy EnableAccessPolicy |
| `get-access-policy-get-all-access-policies-by-application` | GET | `/AccessPolicy/GetAllAccessPoliciesByApplication` | get AccessPolicy GetAllAccessPoliciesByApplication |
| `get-access-policy-get-all-grant-and-deny-policies` | GET | `/AccessPolicy/GetAllGrantAndDenyPolicies` | get AccessPolicy GetAllGrantAndDenyPolicies |
| `get-access-policy-search-access-policy-by-name` | GET | `/AccessPolicy/SearchAccessPolicyByName` | get AccessPolicy SearchAccessPolicyByName |
| `delete-application` | DELETE | `/Application` | delete Application |
| `get-application` | GET | `/Application` | get Application |
| `post-application` | POST | `/Application` | post Application |
| `put-application` | PUT | `/Application` | put Application |
| `get-application-application-guid` | GET | `/Application/{ApplicationGuid}` | get Application ApplicationGuid |
| `get-application-get-applications-having-permissions` | GET | `/Application/GetApplicationsHavingPermissions` | get Application GetApplicationsHavingPermissions |
| `get-application-search-application-by-name` | GET | `/Application/SearchApplicationByName` | get Application SearchApplicationByName |
| `post-authorize-access-token` | POST | `/Authorize/AccessToken` | post Authorize AccessToken |
| `post-authorize-refresh-token` | POST | `/Authorize/RefreshToken` | post Authorize RefreshToken |
| `delete-identity-group` | DELETE | `/IdentityGroup` | delete IdentityGroup |
| `get-identity-group` | GET | `/IdentityGroup` | get IdentityGroup |
| `post-identity-group` | POST | `/IdentityGroup` | post IdentityGroup |
| `put-identity-group` | PUT | `/IdentityGroup` | put IdentityGroup |
| `post-identity-group-assign-user-to-identity-group` | POST | `/IdentityGroup/AssignUserToIdentityGroup` | post IdentityGroup AssignUserToIdentityGroup |
| `get-identity-group-get-identity-group` | GET | `/IdentityGroup/GetIdentityGroup` | get IdentityGroup GetIdentityGroup |
| `get-identity-group-search-identity-group` | GET | `/IdentityGroup/SearchIdentityGroup` | get IdentityGroup SearchIdentityGroup |
| `delete-module` | DELETE | `/Module` | delete Module |
| `get-module` | GET | `/Module` | get Module |
| `post-module` | POST | `/Module` | post Module |
| `put-module` | PUT | `/Module` | put Module |
| `get-module-get-all-application-modules-having-permissions` | GET | `/Module/GetAllApplicationModulesHavingPermissions` | get Module GetAllApplicationModulesHavingPermissions |
| `get-module-get-module-by-id` | GET | `/Module/GetModuleById` | get Module GetModuleById |
| `get-module-get-module-by-name` | GET | `/Module/GetModuleByName` | get Module GetModuleByName |
| `post-oip-get-clients-data` | POST | `/Oip/GetClientsData` | post Oip GetClientsData |
| `get-oip-get-firm-client-staff` | GET | `/Oip/GetFirmClientStaff` | get Oip GetFirmClientStaff |
| `get-oip-get-firm-offices` | GET | `/Oip/GetFirmOffices` | get Oip GetFirmOffices |
| `get-oip-get-firm-positions` | GET | `/Oip/GetFirmPositions` | get Oip GetFirmPositions |
| `post-oip-get-staff-details` | POST | `/Oip/GetStaffDetails` | post Oip GetStaffDetails |
| `get-oip-get-staff-profile` | GET | `/Oip/GetStaffProfile` | get Oip GetStaffProfile |
| `post-oip-get-staff-with-crs-label` | POST | `/Oip/GetStaffWithCRSLabel` | post Oip GetStaffWithCRSLabel |
| `post-on-boarding` | POST | `/OnBoarding` | post OnBoarding |
| `delete-permission` | DELETE | `/Permission` | delete Permission |
| `get-permission` | GET | `/Permission` | get Permission |
| `post-permission` | POST | `/Permission` | post Permission |
| `put-permission` | PUT | `/Permission` | put Permission |
| `get-permission-find-permission` | GET | `/Permission/FindPermission` | get Permission FindPermission |
| `get-permission-get-all-permission-by-module-id` | GET | `/Permission/GetAllPermissionByModuleID` | get Permission GetAllPermissionByModuleID |
| `get-permission-search-permission` | GET | `/Permission/SearchPermission` | get Permission SearchPermission |
| `delete-resource-group` | DELETE | `/ResourceGroup` | delete ResourceGroup |
| `get-resource-group` | GET | `/ResourceGroup` | get ResourceGroup |
| `post-resource-group` | POST | `/ResourceGroup` | post ResourceGroup |
| `put-resource-group` | PUT | `/ResourceGroup` | put ResourceGroup |
| `get-resource-group-get-resource-group` | GET | `/ResourceGroup/GetResourceGroup` | get ResourceGroup GetResourceGroup |
| `get-resource-group-get-resource-type-guid` | GET | `/ResourceGroup/GetResourceTypeGuid` | get ResourceGroup GetResourceTypeGuid |
| `get-resource-group-search-resource-group-policy-by-name` | GET | `/ResourceGroup/SearchResourceGroupPolicyByName` | get ResourceGroup SearchResourceGroupPolicyByName |
| `delete-roles` | DELETE | `/Roles` | delete Roles |
| `get-roles` | GET | `/Roles` | get Roles |
| `post-roles` | POST | `/Roles` | post Roles |
| `put-roles` | PUT | `/Roles` | put Roles |
| `get-roles-page-index-page-size` | GET | `/Roles/{PageIndex}/{PageSize}` | get Roles PageIndex PageSize |
| `get-roles-role-id` | GET | `/Roles/{RoleId}` | get Roles RoleId |
| `post-roles-assign-user-to-role` | POST | `/Roles/AssignUserToRole` | post Roles AssignUserToRole |
| `get-roles-search-role-by-name` | GET | `/Roles/SearchRoleByName` | get Roles SearchRoleByName |

## Platform Demo (`platform-demo`)

Gateway demo service: token, anonymous, secure and latency test calls.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `access-token` | GET | `/api/Token/AccessToken` | AccessToken |
| `user-anonymous-call` | GET | `/api/AuthScopes/GetUserAnonymous` | UserAnonymousCall |
| `user-secure-call` | GET | `/api/AuthScopes/GetUserSecure` | UserSecureCall |
| `user-with-backend-latency-call` | GET | `/api/Latency/GetUserWithBackendLatency` | UserWithBackendLatencyCall |
| `user-with-gateway-latency-call` | GET | `/api/Latency/GetUserWithGatewayLatency` | UserWithGatewayLatencyCall |

## Platform Demo - Secondary (`platform-demo-secondary`)

Second instance of the gateway demo service.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `access-token` | GET | `/api/Token/AccessToken` | AccessToken |
| `user-anonymous-call` | GET | `/api/AuthScopes/GetUserAnonymous` | UserAnonymousCall |
| `user-secure-call` | GET | `/api/AuthScopes/GetUserSecure` | UserSecureCall |
| `user-with-backend-latency-call` | GET | `/api/Latency/GetUserWithBackendLatency` | UserWithBackendLatencyCall |
| `user-with-gateway-latency-call` | GET | `/api/Latency/GetUserWithGatewayLatency` | UserWithGatewayLatencyCall |

## Practice Internal APIs (`practice-internal`)

Practice internal helpers: a B2B token and a Workflow-integration feature check.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-b2-b-token` | GET | `/v1.0/GetB2BToken` | GetB2BToken |
| `is-practice-wfint-feature-enabled` | GET | `/v1.0/IsPracticeWFINTFeatureEnabled` | IsPracticeWfintFeatureEnabled |

## Practice Invoicing (`practice-invoicing`)

Practice invoicing v2: invoice lookup and an invoice's payment transactions.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `invoice-lookup` | POST | `/v2.0/LookUp` | InvoiceLookup |
| `payment-transactions` | GET | `/v2.0/{invoiceguid}/PaymentTransactions` | PaymentTransactions |

## Practice TimeCapture Transactions (`time-capture-transactions`)

Practice time capture transactions (newer REST API): create, read, update, delete and search transactions, timers, weekly totals and lookups.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `calculate-rate-and-amount` | POST | `/v1.0/CalculateRateAndAmount` | Calculates adjusted rate and amount |
| `get-clients-for-seed-data` | POST | `/v1.0/ClientSearch` | Client Search |
| `create-transaction` | POST | `/v1.0/Transaction` | Create Transaction |
| `create-timer-transaction` | POST | `/v1.0/timers` | Creates a timer transaction for the provided request payload. |
| `delete-time-capture-transaction` | DELETE | `/v1.0/Transaction` | Delete Transactions |
| `get-firm-error-condition-lookup` | GET | `/v1.0/FirmErrorConditionLookup` | Firm error condition lookup. |
| `client-details-by-client-guid` | GET | `/v1.0/ClientDetailsByClientGuid/{clientGuid}` | Get Client Details |
| `get-firm-practice` | GET | `/v1.0/GetFirmPractice` | Get Practice Firm Information |
| `get-transaction-by-wip-guid` | GET | `/v1.0/Transaction/{wipGuid}` | Get Transaction by WipGuid |
| `get-staff-details-by-user-guid` | GET | `/v1.0/StaffDetailsByUserGuid` | GetStaffDetailsByUserGuid |
| `get-project-actuals` | GET | `/v1.0/ProjectActuals/{projectGuid}` | Project actuals by project guid. |
| `get-project-details-by-guid` | GET | `/v1.0/ProjectDetails/{projectGuid}` | Project details by project guid. |
| `project-lookup-by-client-guid` | GET | `/v1.0/ProjectLookup/{clientGuid}` | Project Lookup by Client Guid |
| `get-reason-code-lookup` | GET | `/v1.0/ReasonCodeLookup/{type}` | Reason code lookup. |
| `get-timer-records` | GET | `/v1.0/timers/{staffGuid}` | Retrieves timer records for a specific staff member. |
| `get-weekly-totals` | GET | `/v1.0/WeeklyTotals` | Retrieves weekly and monthly totals for DailyEntry week totals panel. |
| `service-code-lookup` | GET | `/v1.0/ServiceCodeLookup` | Service code lookup. |
| `staff-details-by-staff-guid` | GET | `/v1.0/StaffDetailsByStaffGuid` | Staff details by staff guid |
| `sub-activity-lookup` | GET | `/v1.0/SubActivityLookup/{taskId}` | Sub-activity lookup |
| `get-task-look-up-by-client-guid` | GET | `/v1.0/TaskLookUp/{clientGuid}` | Task Lookup by Client Guid |
| `transaction-search` | POST | `/v1.0/transactionsearch` | Transaction search |
| `update-transaction` | PUT | `/v1.0/Transaction/{wipGuid}` | Update Transaction |
| `update-transaction-staff` | PATCH | `/v1.0/Transactions/Staff` | Updates staff assignment for one or more WIP records. |
| `update-project-actuals` | PUT | `/v1.0/ProjectActuals` | Updates supplied project and optional selected-workstep actuals. |
| `update-time-capture-status` | PATCH | `/v1.0/Transactions/Status` | Updates the status of one or more time capture (WIP) transactions. |
| `update-transaction-date` | PATCH | `/v1.0/Transactions/Date` | Updates transaction date for one or more WIP records. |
| `get-work-location-lookup` | GET | `/v1.0/WorkLocationLookUp` | Work location lookup |

## Practice Workflow Integration API Service (`practice-workflow`)

Practice and Workflow integration: billable activities, sub-activities, types and statuses, account sync status and feature flags.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `bulk-process-deleted-billable-activity` | POST | `/v1/BulkDeletedBillableActivity` | BulkProcessDeletedBillableActivity |
| `bulk-upsert-billable-activity` | POST | `/v1/BulkBillableActivity` | BulkUpsertBillableActivity |
| `bulk-upsert-billable-activity-status` | POST | `/v1/BulkBillableActivityStatus` | BulkUpsertBillableActivityStatus |
| `bulk-upsert-billable-activity-type` | POST | `/v1/BulkBillableActivityType` | BulkUpsertBillableActivityType |
| `bulk-upsert-billable-firm-category` | POST | `/v1/BulkBillableFirmCategory` | BulkUpsertBillableFirmCategory |
| `bulk-upsert-billable-sub-activity` | POST | `/v1/BulkBillableSubActivity` | BulkUpsertBillableSubActivity |
| `create-billable-activity-item` | POST | `/v1/BillableActivity` | CreateBillableActivityItem |
| `create-billable-activity-status` | POST | `/v1/BillableActivityStatus` | CreateBillableActivityStatus |
| `create-billable-activity-type` | POST | `/v1/BillableActivityType` | CreateBillableActivityType |
| `create-bill-sub-activity-item` | POST | `/v1/BillableSubActivity` | CreateBillSubActivityItem |
| `delete-billable-activity` | DELETE | `/v1/BillableActivity/{externalActivityId}/{activityTenantID}` | DeleteBillableActivity |
| `delete-billable-activity-status` | DELETE | `/v1/BillableActivityStatus/{externalActivityParentID}/{externalActivityStatusID}/{categoryID}/{activityTenantId}` | DeleteBillableActivityStatus |
| `delete-billable-activity-type` | DELETE | `/v1/BillableActivityType/{externalActivityParentID}/{externalActivityTypeID}/{activityTenantId}` | DeleteBillableActivityType |
| `delete-billable-sub-activity` | DELETE | `/v1/BillableSubActivity/{externalSubActivityId}/{externalActivityId}` | DeleteBillableSubActivity |
| `get-existing-activity-ids` | POST | `/v1/BulkBillableActivity/existingActivityIds` | GetExistingActivityIds |
| `get-statuses-by-parent-ids` | POST | `/v1/BulkBillableActivityStatus/byParentIds` | GetStatusesByParentIds |
| `get-sub-activities-by-activity-ids` | POST | `/v1/BulkBillableSubActivity/byActivityIds` | GetSubActivitiesByActivityIds |
| `get-types-by-parent-ids` | POST | `/v1/BulkBillableActivityType/byParentIds` | GetTypesByParentIds |
| `get-v1-account-sync-status-id` | GET | `/v1/AccountSyncStatus/{account_id}` | GetV1AccountSyncStatusId |
| `get-v1-feature-flag-enabled-accounts` | GET | `/v1/FeatureFlag/EnabledAccounts` | GetV1FeatureFlagEnabledAccounts |
| `get-v1-feature-flag-pod-enabled-accounts` | GET | `/v1/FeatureFlag/PodEnabledAccounts` | GetV1FeatureFlagPodEnabledAccounts |
| `get-v1-feature-flag-real-time-sync-enabled` | GET | `/v1/FeatureFlag/RealTimeSyncEnabled/{accountId}` | GetV1FeatureFlagRealTimeSyncEnabled |
| `post-v1-account-sync-status` | POST | `/v1/AccountSyncStatus` | PostV1AccountSyncStatus |
| `post-v1-receiver-receive` | POST | `/v1/Receiver/receive` | PostV1ReceiverReceive |
| `put-v1-account-sync-status` | PUT | `/v1/AccountSyncStatus` | PutV1AccountSyncStatus |
| `get-message` | GET | `/v1/Receiver/message` | Returns a secure message. |
| `update-billable-activity` | PUT | `/v1/BillableActivity/{externalActivityId}` | UpdateBillableActivity |
| `update-billable-activity-status` | PUT | `/v1/BillableActivityStatus/{externalActivityParentID}/{externalActivityStatusID}` | UpdateBillableActivityStatus |
| `update-billable-activity-type` | PUT | `/v1/BillableActivityType/{externalActivityParentID}/{externalActivityTypeID}` | UpdateBillableActivityType |
| `update-billable-sub-activity` | PUT | `/v1/BillableSubActivity/{externalActivityId}/{externalSubActivityId}` | UpdateBillableSubActivity |

## Privileges (`privileges`)

Client access privileges: grant or revoke a staff member's access to a client, and list who can access what.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `post-client-access` | POST | `/v1/Client/GrantAccess` | Grant Access |
| `put-client-access` | PUT | `/v1/Client/RevokeAccess` | Revoke Access |
| `post-view-clients-by-staff` | POST | `/v1/Client/ViewClientsByStaff` | View clients that a staff is allowed to access |
| `post-view-staff-by-client` | POST | `/v1/Client/ViewStaffsByClient` | View staff allowed to access a client |

## Profile Service v1 (`profile`)

Profile Service GraphQL endpoint.

GraphQL endpoint: `POST /api/profileservice/v1`. Command: `cch-practice-cli profile query`.

## Publisher API (`publisher`)

Event publisher registry: publishers and their event types.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-api-v1-publisher` | GET | `/api/v1/Publisher` | get api v1 Publisher |
| `post-api-v1-publisher` | POST | `/api/v1/Publisher` | post api v1 Publisher |
| `delete-api-v1-publisher-id` | DELETE | `/api/v1/Publisher/{id}` | delete api v1 Publisher id |
| `get-api-v1-publisher-id` | GET | `/api/v1/Publisher/{id}` | get api v1 Publisher id |
| `put-api-v1-publisher-id` | PUT | `/api/v1/Publisher/{id}` | put api v1 Publisher id |
| `get-api-v1-publisher-status-id` | GET | `/api/v1/Publisher/Status/{id}` | get api v1 Publisher Status id |
| `post-api-v1-publisher-subscribe` | POST | `/api/v1/Publisher/Subscribe` | post api v1 Publisher Subscribe |
| `post-api-v1-publisher-validate` | POST | `/api/v1/Publisher/Validate` | post api v1 Publisher Validate |
| `get-api-v1-publisher-event` | GET | `/api/v1/PublisherEvent` | get api v1 PublisherEvent |
| `post-api-v1-publisher-event` | POST | `/api/v1/PublisherEvent` | post api v1 PublisherEvent |
| `get-api-v1-publisher-event-publisher-id` | GET | `/api/v1/PublisherEvent/{publisherId}` | get api v1 PublisherEvent publisherId |
| `put-api-v1-publisher-event-publisher-id` | PUT | `/api/v1/PublisherEvent/{publisherId}` | put api v1 PublisherEvent publisherId |
| `delete-api-v1-publisher-event-publisher-id-event-type-id` | DELETE | `/api/v1/PublisherEvent/{publisherId}/{eventTypeId}` | delete api v1 PublisherEvent publisherId eventTypeId |
| `get-api-v1-publisher-event-publisher-id-event-type-id` | GET | `/api/v1/PublisherEvent/{publisherId}/{eventTypeId}` | get api v1 PublisherEvent publisherId eventTypeId |

## QuickstartAPI (`quickstart`)

Quickstart setup wizard back end: firm info and configuration, staff, tax signers, security groups, licensing and return configuration sets.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-api-e-learning-course-get-staff-learning-info` | GET | `/api/ELearningCourse/get/StaffLearningInfo` | get api ELearningCourse get StaffLearningInfo |
| `get-api-firm-config-get-feature-manager-mfa-remember-device` | GET | `/api/FirmConfig/GetFeatureManagerMFARememberDevice` | get api FirmConfig GetFeatureManagerMFARememberDevice |
| `post-api-staff-info-staff-create` | POST | `/api/StaffInfo/Staff/create` | Creates the staff detail using the specified staff list object |
| `post-api-staff-info-staff-phone-create` | POST | `/api/StaffInfo/Staff/phone/create` | Creates the staff phone detail using the specified phone objects |
| `post-api-firm-info-disable-isw` | POST | `/api/FirmInfo/disableISW` | Disables the isw |
| `get-api-ids-get-client-structure-status` | GET | `/api/Ids/getClientStructureStatus` | Get Client Structure Status |
| `get-api-staff-info-staff-guid-office-guid-business-unit-guid` | GET | `/api/StaffInfo/{staffGuid}/{officeGuid}/{businessUnitGuid}` | Get Staff info details |
| `post-access-token` | POST | `/api/Authorize/AccessToken` | Gets Access Token |
| `post-api-authorize-refresh-token` | POST | `/api/Authorize/RefreshToken` | Gets Refresh Token |
| `get-api-licensing-get-staff-product-assignment` | GET | `/api/Licensing/GetStaffProductAssignment` | Gets the all configurationsets |
| `get-api-return-configuration-get-all-configurationsets` | GET | `/api/ReturnConfiguration/GetAllConfigurationsets` | Gets the all configurationsets |
| `get-api-firm-config-load-firm-configuration` | GET | `/api/FirmConfig/LoadFirmConfiguration` | Gets the all firm configuration |
| `get-api-licensing-get-firm-level-ax-te-license` | GET | `/api/Licensing/get/firmLevel/AxTE/license` | Gets the all GetUserFirmAndOverLicensedProductInfo |
| `get-api-licensing-get-available-product-licenses-staff-guid` | GET | `/api/Licensing/GetAvailableProductLicenses/{staffGuid}` | Gets the available product licenses using the specified staff guid |
| `get-api-return-configuration-get-configuration-set-config-set-id` | GET | `/api/ReturnConfiguration/GetConfigurationSet/{configSetId}` | Gets the configuration set using the specified config set id |
| `get-api-staff-info-get-countries-info` | GET | `/api/StaffInfo/getCountriesInfo` | Gets the countries info |
| `get-api-return-configuration-get-default-configurationset` | GET | `/api/ReturnConfiguration/GetDefaultConfigurationset` | Gets the default configurationset |
| `get-api-efile-notifications-get-efile-notifications-configuration-config-set-id` | GET | `/api/EfileNotifications/get/efileNotificationsConfiguration/{configSetId}` | Gets the efile configuration set using the specified config set id |
| `get-api-efile-settings-get-efile-settings-configuration-config-set-id` | GET | `/api/EfileSettings/get/efileSettingsConfiguration/{configSetId}` | Gets the efile configuration set using the specified config set id |
| `get-api-return-configuration-efile-get-configuration-set-config-set-id` | GET | `/api/ReturnConfiguration/efile/GetConfigurationSet/{configSetId}` | Gets the efile configuration set using the specified config set id |
| `get-api-firm-info-get-firm-configuration` | GET | `/api/FirmInfo/getFirmConfiguration` | Gets the firm configuration |
| `get-api-watermark-info-get-watermark-configuration-firm-guid` | GET | `/api/WatermarkInfo/getWatermarkConfiguration/{firmGuid}` | Gets the firm configuration |
| `get-api-ids-get-client-dropdown-data` | GET | `/api/Ids/getClientDropdownData` | Gets the firm setup reference details |
| `get-api-letter-header-and-footer-get-config-set-id` | GET | `/api/LetterHeaderAndFooter/get/{configSetId}` | Gets the letter setting configuration set using the specified config set id |
| `get-api-return-configuration-letter-setting-get-config-set-id` | GET | `/api/ReturnConfiguration/letterSetting/Get/{configSetId}` | Gets the letter setting configuration set using the specified config set id |
| `get-api-staff-info-staff-details` | GET | `/api/StaffInfo/staff/details` | Gets the list of staff details |
| `get-api-letter-header-and-footer-get-original-image-config-set-id` | GET | `/api/LetterHeaderAndFooter/get/Original/Image/{configSetId}` | Gets the original image data using the specified config set id |
| `get-api-print-settings-get-print-settings-config-set-id` | GET | `/api/PrintSettings/GetPrintSettings/{configSetId}` | Gets the other returns Print settings set using the specified config set id |
| `get-api-staff-info-staff-phone-info-staff-id` | GET | `/api/StaffInfo/staff/phone/info/{staffId}` | Gets the phone detail by staff id using the specified staff id |
| `get-api-staff-info-get-phone-type` | GET | `/api/StaffInfo/getPhoneType` | Gets the phone type |
| `get-api-staff-info-get-staff-and-phone-staff-guid-office-guid-business-unit-guid` | GET | `/api/StaffInfo/getStaffAndPhone/{staffGuid}/{officeGuid}/{businessUnitGuid}` | Gets the staff and phone info using the specified staff guid |
| `get-api-staff-info-get-staff-contact-info-staff-guid-office-guid-business-unit-guid` | GET | `/api/StaffInfo/getStaffContactInfo/{staffGuid}/{officeGuid}/{businessUnitGuid}` | Gets the staff contact info using the specified staff guid |
| `get-api-staff-info-staff-staff-id` | GET | `/api/StaffInfo/staff/{staffId}` | Gets the staff details by staff id using the specified staff id |
| `get-api-tax-signer-staff-guid` | GET | `/api/TaxSigner/{staffGuid}` | Gets the staff guid |
| `get-api-standard-security-group-get-staff-guid` | GET | `/api/StandardSecurityGroup/Get/{staffGuid}` | Gets the standard security group using the specified staff guid |
| `get-api-permission-gettaxsignerpermissions-staff-guid-office-guid-business-unit-guid` | GET | `/api/Permission/gettaxsignerpermissions/{staffGuid}/{officeGuid}/{businessUnitGuid}` | Gets the tax signer permissions using the specified staff guid |
| `get-api-firm-info` | GET | `/api/FirmInfo` | Gets this instance |
| `get-api-ids-get-client-ids` | GET | `/api/Ids/getClientIds` | Gets this instance |
| `get-api-learning-get-video-json` | GET | `/api/Learning/get/VideoJson` | Gets this instance |
| `get-health-check` | GET | `/HealthCheck` | Health Check |
| `post-api-tax-signer` | POST | `/api/TaxSigner` | Posts the tax signer info |
| `put-api-tax-signer` | PUT | `/api/TaxSigner` | Puts the tax signer info |
| `get-api-learning-remove-cache` | GET | `/api/Learning/remove/cache` | Removes the cache |
| `put-api-efile-notifications-save` | PUT | `/api/EfileNotifications/save` | Saves the configuration set using the specified return configuration efile request ui |
| `put-api-efile-settings-save` | PUT | `/api/EfileSettings/save` | Saves the configuration set using the specified return configuration efile request ui |
| `put-api-return-configuration-efile-save` | PUT | `/api/ReturnConfiguration/efile/save` | Saves the configuration set using the specified return configuration efile request ui |
| `put-api-return-configuration-save-configuration-set` | PUT | `/api/ReturnConfiguration/SaveConfigurationSet` | Saves the configuration set using the specified return configuration master request ui |
| `put-api-firm-config-save-firm-configuration` | PUT | `/api/FirmConfig/SaveFirmConfiguration` | Saves the firm configuration settings using the provided request |
| `put-api-return-configuration-letter-settings-save` | PUT | `/api/ReturnConfiguration/letterSettings/save` | Saves the letter settings configuration set using the specified return configuration le... |
| `put-api-letter-header-and-footer-original-image-save` | PUT | `/api/LetterHeaderAndFooter/OriginalImage/save` | Saves the origninal image data using the specified return configuration stationery requ... |
| `put-api-print-settings-save-print-setting` | PUT | `/api/PrintSettings/SavePrintSetting` | Saves the print setting request ui |
| `put-api-letter-header-and-footer-stationery-save` | PUT | `/api/LetterHeaderAndFooter/stationery/save` | Saves the stationery configuration set using the specified return configuration station... |
| `post-api-e-learning-course-send-dynamic-email` | POST | `/api/ELearningCourse/SendDynamicEmail` | Sends a dynamic email with attachments |
| `get-api-return-configuration-closing-signature-option` | GET | `/api/ReturnConfiguration/ClosingSignatureOption` | Taxes the parameter values collection |
| `get-api-return-configuration-notification-parameter-values-parameter-code` | GET | `/api/ReturnConfiguration/NotificationParameterValues/{parameterCode}` | Taxes the parameter values collection |
| `put-api-licensing-update` | PUT | `/api/Licensing/update` | Update axcerss tax license |
| `post-api-firm-info-update-firm-configuration` | POST | `/api/FirmInfo/updateFirmConfiguration` | Updates the firm configuration using the specified wizard state |
| `put-api-ids-update-client-ids` | PUT | `/api/Ids/updateClientIds` | Updates the firm default setup |
| `post-api-firm-info` | POST | `/api/FirmInfo` | Updates the firm info |
| `post-api-standard-security-group-add-standard-security-groups-license` | POST | `/api/StandardSecurityGroup/add/standardSecurityGroups/license` | Updates the ssg and lic for first time staff using the specified staff guid |
| `put-api-standard-security-group-update-ssg-license-staff-guid` | PUT | `/api/StandardSecurityGroup/update/ssg/license/{staffGuid}` | Updates the ssg and lic for first time staff using the specified staff guid |
| `post-api-staff-info-update-staff-and-phone` | POST | `/api/StaffInfo/UpdateStaffAndPhone` | Updates the staff and phone using the specified combined staff info |
| `post-api-staff-info-update-staff-contact-info` | POST | `/api/StaffInfo/updateStaffContactInfo` | Updates the staff contact info using the specified staff contact info |
| `post-api-staff-info-staff-update` | POST | `/api/StaffInfo/Staff/update` | Updates the staff detail using the specified staff list object |
| `post-api-staff-info-update-default-admin-info` | POST | `/api/StaffInfo/updateDefaultAdminInfo` | Updates the staff info json |
| `post-api-staff-info-staff-phone-update` | POST | `/api/StaffInfo/Staff/phone/update` | Updates the staff phone detail using the specified phone objects |
| `put-api-standard-security-group-update-standard-security-groups` | PUT | `/api/StandardSecurityGroup/update/standardSecurityGroups` | Updates the standard security group using the specified staff guid |

## Realm Service (`realm`)

Realm service: gateway users, subscriptions, rate limits and license details by realm.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `put-rate-limit` | PUT | `/RateLimit` | Creates or Updates Rate Limits |
| `put-user-id` | PUT | `/User/{id}` | Creates or Updates User in APIM |
| `put-user-subscription` | PUT | `/UserSubscription` | Creates or Updates UserSubscription in APIM |
| `delete-user-id-account` | DELETE | `/User/{id}/{account}` | Deletes User in APIM |
| `get-user-all-license-detail-by-realm-realm` | GET | `/UserAllLicenseDetailByRealm/{realm}` | Gets All License Details of User by Realm |
| `get-rate-limit` | GET | `/RateLimit` | Gets all Rate Limits |
| `get-accounts` | GET | `/accounts` | Gets paginated list of accounts based on search criteria |
| `get-rate-limit-history-by-realm-realm-page-index` | GET | `/RateLimitHistoryByRealm/{realm}/{pageIndex}` | Gets paginated list of rate limit history records by realm and page index |
| `get-rate-limit-history-by-realm-and-subscription-realm-subscription-id-page-index` | GET | `/RateLimitHistoryByRealmAndSubscription/{realm}/{subscriptionId}/{pageIndex}` | Gets paginated list of rate limit history records by realm, subscription id and page index |
| `get-rate-limit-by-subscription-subscription-id` | GET | `/RateLimitBySubscription/{subscriptionId}` | Gets rate limit by subscription id |
| `get-rate-limits-by-realm-realm` | GET | `/RateLimitsByRealm/{realm}` | Gets rate limits by realm |
| `get-user-subscription-is-valid-realm-realm-subscription-id` | GET | `/UserSubscription/IsValidRealm/{realm}/{subscriptionId}` | Gets realm validation status for an existing user subscription by realm and subscriptio... |
| `get-user-apim-sso-token-user-id` | GET | `/User/ApimSsoToken/{userId}` | Gets SSO token from APIM for the user to login to APIM developer portal |
| `get-user-subscription-is-valid-subscription-subscription-id` | GET | `/UserSubscription/IsValidSubscription/{subscriptionId}` | Gets subscription validation status for an existing user subscription by subscription id |
| `get-user-subscription-is-valid-subscription-subscription-id-realm` | GET | `/UserSubscription/IsValidSubscription/{subscriptionId}/{realm}` | Gets subscription validation status for an existing user subscription by subscription i... |
| `get-user-license-detail-by-subscription-id-subscription-id` | GET | `/UserLicenseDetailBySubscriptionId/{subscriptionId}` | Gets UserLicenseDetail by subscriptionId |
| `get-user-subscriptions-page-index` | GET | `/UserSubscriptions/{pageIndex}` | Gets UserSubscription by page index |
| `get-user-subscription-by-realm-realm` | GET | `/UserSubscriptionByRealm/{realm}` | Gets UserSubscription by realm |
| `get-user-subscription-by-realm-realm-include-all` | GET | `/UserSubscriptionByRealm/{realm}/{includeAll}` | Gets UserSubscription by realm |
| `put-transfer-user-subscription` | PUT | `/TransferUserSubscription` | Transfers user subscription from one user to another |

## Staff GraphQL (`staff-graphql`)

Staff GraphQL endpoint, published as a single POST operation.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `post` | POST | `/graphql` | Post |

## Tax Forms Usage (`tax-forms-usage`)

Upload of tax forms usage data files.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `upload-file` | POST | `/usagedata/v1/data` | Upload forms usage data file |

## Tax k1api (`tax-k1`)

K-1 exchange: K-1 entities, activities, mappings, reclassification, and import and export workflows.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `post-api-activities-get-activities` | POST | `/api/Activities/GetActivities` | post api Activities GetActivities |
| `post-api-activities` | POST | `/api/Activities?sourceReturnGuid={sourceReturnGuid}` | post api Activities |
| `post-api-k1-entity-bulk-delete` | POST | `/api/K1Entity/BulkDelete` | post api K1Entity BulkDelete |
| `post-api-k1-entity-entities` | POST | `/api/K1Entity/Entities` | post api K1Entity Entities |
| `post-api-k1-entity-matching-entities` | POST | `/api/K1Entity/MatchingEntities` | post api K1Entity MatchingEntities |
| `post-api-k1-entity-save-matching-axcess-entities` | POST | `/api/K1Entity/SaveMatchingAxcessEntities` | post api K1Entity SaveMatchingAxcessEntities |
| `post-api-k1-mapping` | POST | `/api/K1Mapping` | post api K1Mapping |
| `get-api-k1-mapping-filter` | GET | `/api/K1Mapping/filter?taxYear={taxYear}` | get api K1Mapping filter |
| `get-api-k1-mapping-status` | GET | `/api/K1Mapping/status?taskId={taskId}` | get api K1Mapping status |
| `post-api-k1-mapping-deploy` | POST | `/api/K1MappingDeploy` | post api K1MappingDeploy |
| `get-api-k1-mapping-deploy-status` | GET | `/api/K1MappingDeploy/status?taskId={taskId}` | get api K1MappingDeploy status |
| `post-api-k1-reclass` | POST | `/api/K1Reclass` | post api K1Reclass |
| `post-api-k1-reclass-skip-line-save` | POST | `/api/K1Reclass/SkipLineSave` | post api K1Reclass SkipLineSave |
| `post-api-k1-reclass-undo-line-reclass` | POST | `/api/K1Reclass/UndoLineReclass` | post api K1Reclass UndoLineReclass |
| `post-api-k1-workflow-export` | POST | `/api/K1Workflow/Export` | post api K1Workflow Export |
| `get-api-k1-workflow-function-status` | GET | `/api/K1Workflow/FunctionStatus` | get api K1Workflow FunctionStatus |
| `post-api-k1-workflow-import` | POST | `/api/K1Workflow/Import` | post api K1Workflow Import |
| `get-api-k1-workflow-import-has-new-imports-target-return-guid-client-id-tax-year` | GET | `/api/K1Workflow/Import/HasNewImports/{targetReturnGuid}/{clientId}/{taxYear}` | get api K1Workflow Import HasNewImports targetReturnGuid clientId taxYear |
| `delete-api-k1-workflow-purge-history` | DELETE | `/api/K1Workflow/PurgeHistory` | delete api K1Workflow PurgeHistory |
| `get-api-k1-workflow-terminate-function` | GET | `/api/K1Workflow/TerminateFunction` | get api K1Workflow TerminateFunction |
| `post-api-k1-workflow-verify` | POST | `/api/K1Workflow/Verify` | post api K1Workflow Verify |
| `get-api-status-source-return-guid-status` | GET | `/api/Status/{sourceReturnGuid}/status` | get api Status sourceReturnGuid status |
| `get-health-check` | GET | `/HealthCheck` | get HealthCheck |
| `post-api-activities-delete` | POST | `/api/Activities/Delete?sourceReturnGuid={sourceReturnGuid}&targetReturnGuid={targetReturnGuid}&entityNumber={entityNumber}&targetActivityNumber={targetActivityNumber}` | post api Activities Delete |
| `post-api-activities-delete-all` | POST | `/api/Activities/DeleteAll?targetReturnGuid={targetReturnGuid}&entityNumber={entityNumber}` | post api Activities DeleteAll |
| `post-api-activities-delete-by-entity` | POST | `/api/Activities/DeleteByEntity?targetReturnGuid={targetReturnGuid}&entityNumber={entityNumber}` | post api Activities DeleteByEntity |
| `post-api-activities-prior-year-k1` | POST | `/api/Activities/PriorYearK1?priorYearReturnGuid={priorYearReturnGuid}&currentYearReturnGuid={currentYearReturnGuid}` | post api Activities PriorYearK1 |
| `get-api-activities` | GET | `/api/Activities?sourceReturnGuid={sourceReturnGuid}&targetReturnGuid={targetReturnGuid}&clientId={clientId}&returnSession={returnSession}&sourceEntityNumber={sourceEntityNumber}` | get api Activities |
| `post-api-k1-entity-delete` | POST | `/api/K1Entity/Delete?sourceReturnGuid={sourceReturnGuid}&targetReturnGuid={targetReturnGuid}&clientId={clientId}&sourceEntityNumber={sourceEntityNumber}` | post api K1Entity Delete |
| `post-api-k1-entity-delete-imported-entity` | POST | `/api/K1Entity/DeleteImportedEntity?targetReturnGuid={targetReturnGuid}&entityNumber={entityNumber}` | post api K1Entity DeleteImportedEntity |
| `get-api-k1-mapping` | GET | `/api/K1Mapping?sourceTaxSystem={sourceTaxSystem}&targetTaxSystem={targetTaxSystem}&taxYear={taxYear}` | get api K1Mapping |
| `get-api-k1-mapping-deploy` | GET | `/api/K1MappingDeploy?sourceTaxSystem={sourceTaxSystem}&targetTaxSystem={targetTaxSystem}&taxYear={taxYear}` | get api K1MappingDeploy |
| `get-api-k1-reclass` | GET | `/api/K1Reclass?sourceReturnGuid={sourceReturnGuid}&clientId={clientId}&sourceEntityNumber={sourceEntityNumber}&returnSession={returnSession}&targetReturnGuid={targetReturnGuid}` | get api K1Reclass |
| `post-api-k1-workflow-auto-import` | POST | `/api/K1Workflow/AutoImport?Taxyear={Taxyear}&SourceTaxType={SourceTaxType}&SourceTaxId={SourceTaxId}&ClientId={ClientId}` | post api K1Workflow AutoImport |
| `post-api-k1-workflow-export-standard-format` | POST | `/api/K1Workflow/ExportStandardFormat?Taxyear={Taxyear}&SourceTaxType={SourceTaxType}&SourceTaxId={SourceTaxId}&ClientId={ClientId}` | post api K1Workflow ExportStandardFormat |

## TaxPrepAPItpw-prod (`tax-prep`)

Tax Prep calc-session API: open a return in a calc session, read and write fields, grids, notes, tick marks and diagnostics, calculate and print.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `create-session-note` | POST | `/calc-sessions/{sessionId}/notes` | Add a note to the active session |
| `add-return-diagnostic-sign-off` | PUT | `/calc-sessions/{sessionId}/diagnostics/{occurrence}/{code}/{sequence}/sign-off` | Add a sign-off for a single Return Diagnostic |
| `add-tick-mark2` | PUT | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/ticks/{tickType}` | Add a tickmark to a field |
| `add-or-clear-multiple-return-diagnostic-sign-offs` | POST | `/calc-sessions/{sessionId}/diagnostics/sign-offs?matchCode={matchCode}` | Add or clear a sign-off for multiple `DiagnosticItem`s that match the "diagnostic code"... |
| `add-grid-rows2` | POST | `/calc-sessions/{sessionId}/occurrences/{occurrence}/grids/{contentId}/rows` | Add rows to a grid (section or summary) |
| `calculate-return` | POST | `/calc-sessions/{sessionId}/calculateReturn` | Calculates a return |
| `clear-field-value2` | DELETE | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/value` | Clear a field's value |
| `clear-return-diagnostic-sign-off` | DELETE | `/calc-sessions/{sessionId}/diagnostics/{occurrence}/{code}/{sequence}/sign-off` | Clear a sign-off from a single Return Diagnostic |
| `remove-field-estimate2` | DELETE | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/estimate` | Clear the estimate from a field |
| `delete-calc-session` | DELETE | `/calc-sessions/{sessionId}` | Close an active session |
| `create-calc-session` | POST | `/calc-sessions` | Create a new calc session |
| `create-calc-session-from-file` | POST | `/calc-sessions/import` | Create a new calc session from a return file |
| `create-new-form-occurrence` | POST | `/calc-sessions/{sessionId}/occurrences/{occurrence}/{contentId}` | Create a new occurrence of a form or worksheet |
| `delete-note` | DELETE | `/calc-sessions/{sessionId}/notes/{noteId}` | Delete a note |
| `delete-grid-rows2` | DELETE | `/calc-sessions/{sessionId}/occurrences/{occurrence}/grids/{contentId}/rows/{rowInstance}` | Delete a row from a grid (section or summary) |
| `delete-bulk-occurrence` | DELETE | `/calc-sessions/{sessionId}/occurrences/{occurrence}/{contentId}` | Delete all occurrences with matching `contentId` in context of the `occurrence` |
| `delete-all-ticks` | DELETE | `/calc-sessions/{sessionId}/ticks` | Delete all tick marks in a return |
| `delete-ticks-by-type` | DELETE | `/calc-sessions/{sessionId}/ticks/{tickType}` | Delete all tick marks of the specific type in a return |
| `delete-occurrence` | DELETE | `/calc-sessions/{sessionId}/occurrences/{occurrence}` | Delete an occurrence of a form, worksheet or section |
| `delete-occurrence-field` | DELETE | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}` | Delete field value, annotations, tickmarks, etc. |
| `delete-field-list2` | DELETE | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/list` | Delete the list for a field |
| `delete-field-note2` | DELETE | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/note` | Delete the note on a field |
| `download-document` | GET | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/document` | Download a document attachment from a return field |
| `fup-scan-result` | POST | `/fup/scan-result` | FUP scan result callback |
| `fup-scan-result-probe` | HEAD | `/fup/scan-result` | FUP scan result callback reachability probe |
| `get-form-definition` | GET | `/taxsystems/{taxYear}/{systemName}/forms/{formName}/definition` | Get a form definition |
| `list-calc-sessions` | GET | `/calc-sessions` | Get a list of active calc sessions for the authenticated user |
| `get-all-estimates` | GET | `/calc-sessions/{sessionId}/estimates` | Get a list of all estimates in a return |
| `get-all-forms-in-use` | GET | `/calc-sessions/{sessionId}/usage/forms` | Get a list of all forms that are "in use" for a return |
| `get-jurisdictions` | GET | `/calc-sessions/{sessionId}/jurisdictions` | Get a list of all jurisdictions in an open return |
| `get-all-overrides` | GET | `/calc-sessions/{sessionId}/overrides` | Get a list of all overrides in a return |
| `get-all-sys-vars` | GET | `/calc-sessions/{sessionId}/attributes` | Get a list of all sysvars |
| `get-all-ticks` | GET | `/calc-sessions/{sessionId}/ticks` | Get a list of all tick-marks in a return |
| `get-all-worksheets-in-use` | GET | `/calc-sessions/{sessionId}/usage/worksheets` | Get a list of all worksheets that are "in use" for a return |
| `get-session-notes` | GET | `/calc-sessions/{sessionId}/notes` | Get a list of notes for the active session |
| `get-sections-in-use` | GET | `/calc-sessions/{sessionId}/usage/worksheets/{occurrence}` | Get a list of sections "in use" for a worksheet occurrence |
| `get-worksheet-definition` | GET | `/taxsystems/{taxYear}/{systemName}/worksheets/{worksheetName}` | Get a worksheet definition |
| `get-user-active-timings` | GET | `/calc-sessions/{sessionId}/user-active` | Get aggregated user timing totals for a session |
| `get-ticks-by-type` | GET | `/calc-sessions/{sessionId}/ticks/{tickType}` | Get all tick marks of the specific type in a return |
| `get-enum` | GET | `/taxsystems/{taxYear}/{systemName}/enums/{enumName}` | Get an enum definition |
| `get-occurrence-field-data` | GET | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}` | Get data and properties of a specific field |
| `get-return-data` | GET | `/calc-sessions/{sessionId}/data` | Get data for a calc session |
| `get-grid-rows2` | GET | `/calc-sessions/{sessionId}/occurrences/{occurrence}/grids/{contentId}/rows` | Get data for a grid (section or summary) |
| `get-form-header` | GET | `/taxsystems/{taxYear}/{systemName}/forms/{formName}` | Get details about a form |
| `get-calc-session-details` | GET | `/calc-sessions/{sessionId}` | Get details of a calc session |
| `get-note-details` | GET | `/calc-sessions/{sessionId}/notes/{noteId}` | Get details of a specific note |
| `get-tax-system` | GET | `/taxsystems/{taxYear}/{systemName}` | Get details of a tax system |
| `get-dynamic-table-data` | GET | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/dynamicTable` | Get dynamic table data for a field |
| `get-return-diagnostics` | GET | `/calc-sessions/{sessionId}/diagnostics` | Get Return Diagnostics for an open return |
| `get-collaboration-status` | GET | `/calc-sessions/{sessionId}/collaborate/status` | Get the collaboration status mode of the return session |
| `get-collaboration-users` | GET | `/calc-sessions/{sessionId}/collaborate/users` | Get the collaboration users in return session |
| `get-items-count` | POST | `/calc-sessions/{sessionId}/item-count` | Get the count of items in an open return |
| `get-field-estimate2` | GET | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/estimate` | Get the estimate value of a field |
| `get-field-list2` | GET | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/list` | Get the list for a field |
| `get-firm-signers` | GET | `/firm-settings/signers` | Get the list of signers configured for the firm |
| `get-field-note2` | GET | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/note` | Get the note associated with a field |
| `get-field-override2` | GET | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/override` | Get the override value of a field |
| `get-document-upload-status` | GET | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/document/status` | Get upload status and result for a document attachment |
| `get-calc-status` | GET | `/calc-sessions/{sessionId}/calculateReturn/{calcId}` | Gets the current status of the requested calc |
| `import-grid-data` | POST | `/calc-sessions/{sessionId}/occurrences/{occurrence}/grids/{contentId}/import` | Import data into the grid in an open return |
| `healthget` | GET | `/health` | Internal operation for supporting health endpoint passthrough |
| `signalrpost` | POST | `/returnhub/negotiate` | Internal operation for supporting Signal R |
| `get-documents` | GET | `/calc-sessions/{sessionId}/documents` | List all document attachments for an open tax return |
| `get-menu-list` | GET | `/taxsystems/{taxYear}/{systemName}/menus` | List available top-level menus |
| `list-occurrence-fields` | GET | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields` | List field data for a form occurrence. |
| `get-menu-items` | GET | `/taxsystems/{taxYear}/{systemName}/menus/{unit}/{menuName}` | List MenuItems of the specified unit and menu name |
| `list-form-occurrences` | GET | `/calc-sessions/{sessionId}/occurrences/{occurrence}/{contentId}` | List occurrences of a form or worksheet in an open return |
| `list-tax-systems` | GET | `/taxsystems` | List the available tax systems |
| `add-field-estimate2` | PUT | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/estimate` | Mark a field as an estimate |
| `add-field-override2` | PUT | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/override` | Override the calculated value of a field |
| `remove-tick-mark2` | DELETE | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/ticks/{tickType}` | Remove a tickmark from a field |
| `remove-field-override2` | DELETE | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/override` | Remove the override and restore the calculated value of a field |
| `print-return` | POST | `/calc-sessions/{sessionId}/print/return` | Request a new "print return" job |
| `get-print-return-artifact` | GET | `/calc-sessions/{sessionId}/print/return/{jobId}/artifact` | Retrieve the artifact produced by the print return job |
| `get-print-return-job-status` | GET | `/calc-sessions/{sessionId}/print/return/{jobId}/status` | Retrieve the status of a print return job |
| `save-return-data` | GET | `/calc-sessions/{sessionId}/save` | Saves the active calc session |
| `set-collaboration-status` | PUT | `/calc-sessions/{sessionId}/collaborate/status` | Set the collaboration status mode of the return session |
| `set-user-active-ranges` | POST | `/calc-sessions/{sessionId}/user-active` | Set user active ranges |
| `update-note` | PUT | `/calc-sessions/{sessionId}/notes/{noteId}` | Update an existing note |
| `update-field-list2` | PUT | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/list` | Update the list for a field |
| `update-field-note2` | PUT | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/note` | Update the note on a field |
| `update-field-value2` | PUT | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/value` | Update the value of a specific field |
| `keep-alive` | POST | `/calc-sessions/{sessionId}/keep-alive` | Updates a users last activity timestamp in a return session lease |
| `upload-document` | POST | `/calc-sessions/{sessionId}/occurrences/{occurrence}/fields/{fieldName}/document` | Upload an document attachment to a return field |

## Virus Scan API (`virus-scan`)

Virus scan service: scan one or several files and cancel scan requests.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-health` | GET | `/health` | get health |
| `get-api-filescan-cancel` | GET | `/api/filescan/cancel` | Cancel a single request by RequestID. |
| `post-api-filescan-cancel` | POST | `/api/filescan/cancel` | Cancel multiple request IDs. |
| `post-api-filescan-file` | POST | `/api/filescan/file` | Scan file for virus. |
| `post-api-filescan-multiplefile` | POST | `/api/filescan/multiplefile` | Scans multiple files for viruses. |

## WK Axcess Scan Optimizer API (`scan-optimizer`)

Axcess Scan Optimizer: jobs, files, forms, pages, workpapers, AutoFlow, export to tax, billing and settings.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `post-auth-access-token` | POST | `/auth/access-token` | post auth access token |
| `get-auth-csrf-token` | GET | `/auth/csrf-token` | get auth csrf token |
| `post-auth-refresh-token` | POST | `/auth/refresh-token` | post auth refresh token |
| `post-auth-revoke-token` | POST | `/auth/revoke-token` | post auth revoke token |
| `post-entitlements-sync-retry` | POST | `/Entitlements/sync-retry` | post Entitlements sync retry |
| `get-health-check` | GET | `/HealthCheck` | get HealthCheck |
| `get-health-check-readiness` | GET | `/HealthCheck/readiness` | get HealthCheck readiness |
| `get-job-job-id-is-exportable` | GET | `/Job/{jobId}/is-exportable` | get Job jobId is exportable |
| `post-job-create` | POST | `/Job/create` | post Job create |
| `get-permissions-my-rights` | GET | `/permissions/my-rights` | get permissions my rights |
| `post-webhook-process-virus-scan-message` | POST | `/webhook/processVirusScanMessage` | post webhook processVirusScanMessage |
| `get-auto-flow-return-lock-status` | GET | `/AutoFlow/returnLockStatus` | Check if a tax return is locked/open in Tax Services |
| `get-feature-flag` | GET | `/FeatureFlag` | Checks if a specific feature flag is enabled. |
| `get-wk-delete-job-available` | GET | `/WkDeleteJob/available` | get WkDeleteJob available |
| `post-auto-flow-tax-transaction` | POST | `/AutoFlow/taxTransaction` | post AutoFlow taxTransaction |
| `delete-file-delete-file-id` | DELETE | `/file/delete/{fileId}` | Delete a file for a job. |
| `delete-job-job-id` | DELETE | `/Job/{jobId}` | Delete job. |
| `get-workpaper-workpaper-id-download` | GET | `/workpaper/{workpaperId}/download` | get workpaper workpaperId download |
| `get-file-download-job-id` | GET | `/file/download/{jobId}` | Downloads the final file associated with a specific job. |
| `post-export-send-to-tax-job-id` | POST | `/Export/send-to-tax/{jobId}` | Exports the specified forms for a job to the tax system. |
| `post-form-form-page-details` | POST | `/Form/form-page-details` | Get a specific page from a PDF form file along with total page count. |
| `get-auto-flow-iterative-rows-form-id` | GET | `/AutoFlow/iterativeRows/{formId}` | Get AutoFlow iterative rows for an iterative form |
| `get-auto-flow-available-forms-form-id` | GET | `/AutoFlow/availableForms/{formId}` | Get available forms from AutoFlow for a specific form |
| `post-client-search` | POST | `/Client/search` | Get axcess client manager client list |
| `get-reference-data-tax-years` | GET | `/ReferenceData/tax-years` | Get current and prior 2 tax years |
| `post-page-page-details` | POST | `/Page/page-details` | Get Extracted Page Data. |
| `get-job-job-id-statistics` | GET | `/Job/{jobId}/statistics` | Get extraction statistics for a job. |
| `get-job-job-id-details` | GET | `/Job/{jobId}/details` | Get job details. |
| `get-file-file-id-classification-details` | GET | `/file/{fileId}/classification-details` | Get page-level classification details for a file. |
| `get-job-job-id-activities` | GET | `/Job/{jobId}/activities` | Get the job activity history. |
| `get-job-job-id` | GET | `/Job/{jobId}` | Get the job metadata by jobId. |
| `get-job-job-id-status` | GET | `/Job/{jobId}/status` | Get the lightweight status for a single job (used by real-time SignalR updates). |
| `get-job-job-id-files` | GET | `/Job/{jobId}/files` | Get the list of files for a job. |
| `get-job-job-id-forms` | GET | `/Job/{jobId}/forms` | Get the list of forms for a job. |
| `get-job` | GET | `/Job` | Get the list of jobs for a user. |
| `get-job-job-id-return-id-lock-status` | GET | `/Job/{jobId}/return-id-lock-status` | get Job jobId return id lock status |
| `get-auto-flow-tax-return-job-id` | GET | `/AutoFlow/taxReturn/{jobId}` | Get the tax return version associated with a specific job ID from TaxTransaction table |
| `get-formatting-rules` | GET | `/FormattingRules` | Gets formatting reference rules used for field formatting during PDF generation. |
| `get-reference-data-tax-types` | GET | `/ReferenceData/tax-types` | Gets the supported tax types for New Job and Credit Usage. |
| `get-validation-rules` | GET | `/ValidationRules` | get ValidationRules |
| `get-auto-flow-decisions-job-id` | GET | `/AutoFlow/decisions/{jobId}` | get AutoFlow decisions jobId |
| `post-pdf-generation-job-id` | POST | `/PdfGeneration/{jobId}` | Initiates PDF generation for a job (sets status to Job500 when valid). |
| `post-job-job-id-lock-return-id` | POST | `/Job/{jobId}/lock-return-id` | post Job jobId lock return id |
| `delete-job-job-id-wk-delete` | DELETE | `/Job/{jobId}/wk-delete` | delete Job jobId wk delete |
| `get-workpaper-job-id` | GET | `/workpaper/{jobId}` | Lists all workpapers for a job with status and metadata |
| `post-auto-flow-tax-return-job-id-freshness-check` | POST | `/AutoFlow/taxReturn/{jobId}/freshness-check` | Records the observed Tax Services freshness metadata from a job-entry return-list check. |
| `get-billing-balance` | GET | `/billing/balance` | get billing balance |
| `get-account-settings` | GET | `/account-settings` | get account settings |
| `get-auto-flow-tax-returns` | GET | `/AutoFlow/taxReturns?TaxYear={TaxYear}` | Retrieves the tax return ids available for a specific client and year. |
| `get-admin-ledger-summary` | GET | `/admin/ledger/summary` | get admin ledger summary |
| `get-admin-ledger-feature-credit-costs` | GET | `/admin/ledger/feature-credit-costs` | Returns all active per-feature credit cost entries for the "View Cost Details" popover. |
| `post-admin-ledger-client-credit-usage-report` | POST | `/admin/ledger/client-credit-usage-report` | Returns filtered credit usage transactions for the authenticated firm. |
| `post-billing-charge-estimates` | POST | `/billing/charge-estimates` | post billing charge estimates |
| `put-page-page-details-form-id` | PUT | `/Page/page-details/{formId}` | Save Corrected Page Data. |
| `delete-form-form-id` | DELETE | `/Form/{formId}` | Soft-delete a form. |
| `post-auto-flow-tax-return-job-id-refresh` | POST | `/AutoFlow/taxReturn/{jobId}/refresh` | Starts a manual refresh of the linked tax return import data. |
| `post-workpaper-workpaper-id-send-to-document` | POST | `/workpaper/{workpaperId}/send-to-document` | Starts an asynchronous upload of a completed workpaper to Axcess Document. |
| `post-workpaper-job-id-generate` | POST | `/workpaper/{jobId}/generate` | Triggers a Full or Delta workpaper generation for a job. |
| `put-form` | PUT | `/Form` | Update form |
| `post-auto-flow-mode-form-id` | POST | `/AutoFlow/mode/{formId}` | post AutoFlow mode formId |
| `put-account-settings` | PUT | `/account-settings` | put account settings |
| `put-auto-flow-tax-transaction-job-id` | PUT | `/AutoFlow/taxTransaction/{jobId}` | Updates the TaxReturnId of TaxTransaction records. |
| `post-file-upload` | POST | `/file/upload` | Upload a file for a job. |

## WK Axcess Scan Optimizer generic API (`scan-optimizer-v2`)

Axcess Scan Optimizer generic API: file upload, virus-scan webhook and health check.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-health-check` | GET | `/HealthCheck` | get HealthCheck |
| `post-webhook-process-virus-scan-message` | POST | `/webhook/processVirusScanMessage` | post webhook processVirusScanMessage |
| `post-file-upload` | POST | `/file/upload` | Upload files for a job. |

## WK Axcess Scan Optimizer SignalR (`scan-optimizer-signalr-hub`)

Axcess Scan Optimizer SignalR hub: negotiate and server-sent-event transport.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `signal-r-events-connect` | GET | `/` | Processing events SSE connection |
| `signal-r-events-send` | POST | `/` | Send messages over SSE transport |
| `signal-r-negotiate` | POST | `/negotiate` | SignalR Negotiate |

## WK Axcess Scan Optimizer SignalR Negotiate (`scan-optimizer-signalr-negotiate`)

Axcess Scan Optimizer SignalR negotiate endpoint.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `signal-r-negotiate-preflight` | OPTIONS | `/` | Negotiate preflight |
| `signal-r-negotiate` | POST | `/` | SignalR Negotiate with SignalR Service |

## wksupport (`wksupport`)

Support log upload service.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-health` | GET | `/health` | Monitors Supportability API and returns JsonResult describing health status. |
| `post-api-uploads-logs` | POST | `/api/Uploads/Logs` | Uploads a file asynchronously and performs validation, handling, and send email notific... |
| `post-api-v1-uploads-logs` | POST | `/api/v1/Uploads/Logs` | Uploads a file asynchronously and performs validation, handling, and send email notific... |

## Workflow Integration API Service (`workflow-integration`)

Workflow integration feed: categories, task statuses, task types, tasks and checklists for a tenant.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `get-v1-firm-categories` | GET | `/v1/firm/categories` | Fetches all categories for the current tenant. |
| `get-v1-firm-taskstatus` | GET | `/v1/firm/taskstatus` | Fetches all task statuses for the current tenant. |
| `get-v1-firm-tasktype` | GET | `/v1/firm/tasktype` | Fetches all task types for the current tenant. |
| `get-v1-checklist` | GET | `/v1/checklist?fromDate={fromDate}&toDateExclusive={toDateExclusive}` | Fetches checklists for the current tenant. |
| `get-v1-task` | GET | `/v1/task?offSet={offSet}&fromDate={fromDate}&toDateExclusive={toDateExclusive}` | Fetches task details by Axcess account number with pagination. |

## Workflow Migration API Services (`workflow-migration`)

Workstream-to-Workflow migration: mapping tables, batch migration runs and progress.

| Operation | Method | Path | Title |
| --- | --- | --- | --- |
| `post-v1-batch-auth` | POST | `/v1/BatchAuth` | Add or Update auth token |
| `post-v1-category-mapping` | POST | `/v1/CategoryMapping` | Add or Update category mapping for the firm |
| `post-v1-check-list-mapping` | POST | `/v1/CheckListMapping` | Add or Update checklist mapping for the firm |
| `post-v1-complexity-mapping` | POST | `/v1/ComplexityMapping` | Add or Update complexity mapping for the firm |
| `post-v1-custom-field-mapping` | POST | `/v1/CustomFieldMapping` | Add or Update customfield mapping for the firm |
| `post-v1-note-type-mapping` | POST | `/v1/NoteTypeMapping` | Add or Update notetype mapping for the firm |
| `post-v1-priorities-mapping` | POST | `/v1/PrioritiesMapping` | Add or Update priorities mapping for the firm |
| `post-v1-signoff-mapping` | POST | `/v1/SignoffMapping` | Add or Update signoff mapping for the firm |
| `post-v1-status-mapping` | POST | `/v1/StatusMapping` | Add or Update status mapping for the firm |
| `post-v1-task-type-mapping` | POST | `/v1/TaskTypeMapping` | Add or Update tasktype mapping for the firm |
| `post-v1-run-migration` | POST | `/v1/RunMigration` | Create an run migration requests. |
| `delete-v1-category-mapping` | DELETE | `/v1/CategoryMapping` | Delete category and status mapping |
| `delete-v1-task-type-mapping` | DELETE | `/v1/TaskTypeMapping` | Deletes the specified task type identifier. |
| `get-v1-batch-migration` | GET | `/v1/BatchMigration` | Get the Batch Migration details for the selected Project Type |
| `get-v1-batch-migration-progress` | GET | `/v1/BatchMigrationProgress` | Get the Batch Migration Progress Screen details for the selected Firm Id |
| `get-v1-batch-migration-progress-get-batch-migration-report` | GET | `/v1/BatchMigrationProgress/GetBatchMigrationReport` | Get the Batch Migration Report details for the selected Firm Id and Plan Id |
| `get-v1-firm-branch-location` | GET | `/v1/FirmBranchLocation` | Get the list of branch location of the firm |
| `get-v1-category-mapping` | GET | `/v1/CategoryMapping` | Get the list of categories mapping for the firm |
| `get-v1-check-list-mapping` | GET | `/v1/CheckListMapping` | Get the list of checklist mapping for the firm |
| `get-v1-complexity-mapping` | GET | `/v1/ComplexityMapping` | Get the list of complexity mapping for the firm |
| `get-v1-custom-field-mapping` | GET | `/v1/CustomFieldMapping` | Get the list of customfield mapping for the firm |
| `get-v1-delivery-method-mapping` | GET | `/v1/DeliveryMethodMapping` | Get the list of Delivery mapping for the firm |
| `get-v1-mapping-review` | GET | `/v1/MappingReview` | Get the list of mapping review details for the firm |
| `get-v1-note-type-mapping` | GET | `/v1/NoteTypeMapping` | Get the list of notetype mapping for the firm |
| `get-v1-priorities-mapping` | GET | `/v1/PrioritiesMapping` | Get the list of priorities mapping for the firm |
| `get-v1-mapping-review-get-project-template-mapping` | GET | `/v1/MappingReview/GetProjectTemplateMapping` | Get the list of project template mapping for the firm |
| `get-v1-mapping-review-get-project-type-mapping` | GET | `/v1/MappingReview/GetProjectTypeMapping` | Get the list of project type mapping for the firm |
| `get-v1-project-type` | GET | `/v1/ProjectType` | Get the list of project types for showing in the batch migration |
| `get-v1-signoff-mapping` | GET | `/v1/SignoffMapping` | Get the list of signoff mapping for the firm |
| `get-v1-status-mapping` | GET | `/v1/StatusMapping` | Get the list of status mapping for the firm |
| `get-v1-task-type-mapping` | GET | `/v1/TaskTypeMapping` | Get the list of tasktype mapping for the firm |
| `get-v1-custom-field` | GET | `/v1/CustomField` | Get the list of Workstream CustomFields for the firm |
| `get-v1-delivery-method` | GET | `/v1/DeliveryMethod` | Get the list of Workstream Delivery for the firm |
| `get-v1-signoff` | GET | `/v1/Signoff` | Get the list of Workstream Milestone for the firm |
| `get-v1-status` | GET | `/v1/Status` | Get the list of Workstream Status for the firm |
| `get-v1-task-types` | GET | `/v1/TaskTypes` | Get the list of Workstream Templates for the firm |
| `get-v1-category` | GET | `/v1/Category` | Get the list of Workstream Types for the firm |
| `get-v1-responsible-role` | GET | `/v1/ResponsibleRole` | Get the list of Workstream Types for the firm |
| `get-v1-checklist` | GET | `/v1/Checklist` | Get the list of Workstream WorkSteps for the firm |
| `get-v1-user-navigation` | GET | `/v1/UserNavigation` | Get the stepBar and SubStepBar |
| `get-v1-signoff-mapping-get-mapping-errors` | GET | `/v1/SignoffMapping/GetMappingErrors` | Gets the signoff mapping error deatils. |
| `get-v1-status-mapping-get-mapping-errors` | GET | `/v1/StatusMapping/GetMappingErrors` | Gets the status mapping error deatils. |
| `get-v1-task-type-mapping-get-mapping-errors` | GET | `/v1/TaskTypeMapping/GetMappingErrors` | Gets the TaskType mapping error deatils. |
| `post-v1-user-navigation` | POST | `/v1/UserNavigation` | Insert Or Update the stepBar and SubStepBar |
| `post-v1-batch-migration` | POST | `/v1/BatchMigration` | Save Batch migration details |
| `post-v1-delivery-method-mapping` | POST | `/v1/DeliveryMethodMapping` | Save or Edit DeliveryMethod mapping |
| `post-v1-batch-migration-progress-retry-batch-migration` | POST | `/v1/BatchMigrationProgress/RetryBatchMigration` | Update BatchMigrationRetry count and push the retry message in the queue |
