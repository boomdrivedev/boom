# Spec Delta

## REMOVED Requirements

### Requirement: The drive's private list is a table
**Reason**: The person wants no such feature in Boom, and no tool of the family holds a list of private names or checks a text against one (`no-tool-of-the-family-holds-a-list-of-private-names@6c53b5d9736b`).
**Migration**: None. The table held no row in any store, and boom builds a store's tables again from its log.
