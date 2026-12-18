# API inventory

Every API listed at <https://developers.cchaxcess.com/apis> and every operation the portal
publishes for it, as exported on 2026-12-18 while signed in to the portal. This file is
generated from the catalog the CLI embeds: regenerate it with `scripts/inventory.py` after
editing `catalog/`.

**32 APIs, 585 operations.** Each row is callable as
`cch-practice-cli <api> <operation>`.

| # | API | CLI name | Type | Gateway path | Operations |
| ---: | --- | --- | --- | --- | ---: |
| 1 | Audit Engagement API v1 | `audit-engagement-v1` | graphql | `/audit/engagement` | 0 |
| 2 | Audit Engagement API v2 | `audit-engagement-v2` | graphql | `/audit/engagement` | 0 |
| 3 | Authentication Login | `auth-login` | http | `/api/AuthService` | 3 |
| 4 | Authentication Session and Password | `auth-session` | http | `/api/SessionService` | 3 |
| 5 | Client | `client` | http | `/api/ClientService` | 42 |
| 6 | Client Associate | `client-associate` | http | `/api/ClientAssociateService` | 1 |
| 7 | Client Contact | `client-contact` | http | `/api/ClientContactService` | 9 |
| 8 | Client Note | `client-note` | http | `/api/ClientNoteService` | 5 |
| 9 | Common Firm Configuration | `firm` | http | `/api/FirmService` | 64 |
| 10 | Data Scan | `data-scan` | http | `/tax/datascan/v1` | 4 |
| 11 | Document and Portal | `document` | http | `/api/DocumentService` | 42 |
| 12 | Event Subscription Management API (BETA) | `event-subscription` | http | `/eventSubscriptions` | 6 |
| 13 | EventNotificationsManagementAPI | `event-notification` | http | `/EventNotification` | 11 |
| 14 | iQ | `iq` | http | `/oipiqapi/oipiq/api/v2.0` | 11 |
| 15 | Notification | `notification` | http | `/api/NotificationService` | 3 |
| 16 | Oip-data-access | `data-access` | http | `/oipdataaccess` | 147 |
| 17 | Practice Billing and Accounts Receivable | `billing` | http | `/api/PracticeService` | 2 |
| 18 | Practice Client Mailing List | `mailing-list` | http | `/api/ClientMailing` | 11 |
| 19 | Practice Email Invoice Recipient | `email-invoice` | http | `/practice/invoicepreference` | 2 |
| 20 | Practice Service Code Structure | `service-code` | http | `/practice/servicecode` | 11 |
| 21 | Practice Time Capture | `time-capture` | http | `/api/TimeCaptureService` | 20 |
| 22 | Practice Time Capture V2 | `time-capture-v2` | http | `/api/TimeCaptureService/v2.0` | 5 |
| 23 | Staff | `staff` | http | `/api/StaffService` | 27 |
| 24 | Tax Return eFile Status | `efile-status` | http | `/api/ElfStatusService` | 8 |
| 25 | Tax Services V1 (Deprecated) | `tax-v1` | http | `/api/TaxService` | 17 |
| 26 | Tax Services v2 | `tax` | http | `/taxservices/oiptax` | 38 |
| 27 | TaxSearch | `tax-search` | http | `/taxsearch/v1` | 2 |
| 28 | WK Axcess Scan Optimizer SignalR WebSocket Proxy | `scan-optimizer-signalr` | http | `/scanoptimizer/signalr-ws` | 4 |
| 29 | Workflow Firm Services | `workflow-firm` | http | `/vnext/Firm` | 19 |
| 30 | Workflow Scheduler Services | `workflow-scheduler` | http | `/workflow/scheduler` | 5 |
| 31 | Workflow Task Services | `workflow-task` | http | `/vnext/Task` | 57 |
| 32 | Workstream Projects | `workstream` | http | `/api/WorkStreamService` | 6 |

The two Audit Engagement APIs are GraphQL: they have no REST operations, and the CLI
exposes each as `<api> query --query <document>`.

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
