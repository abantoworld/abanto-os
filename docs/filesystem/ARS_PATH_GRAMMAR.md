# ABANTO Root Space (ARS) Path Grammar

**Document Version:** 1.0.0-GRAMMAR  
**Status:** Formal BNF & Parser Specification  

---

## 1. FORMAL BNF GRAMMAR

The ARS path grammar is strictly defined as follows:

```ebnf
Path            ::= RootComponent ( "." Component )*
RootComponent   ::= "[ARS]"
Component       ::= [A-Z0-9] [A-Z0-9_-]*
```

### Examples of Valid Paths
- `[ARS]`
- `[ARS].CORE`
- `[ARS].CORE.KERNEL`
- `[ARS].CORE.ENGINES.EON`
- `[ARS].STORAGE`
- `[ARS].SECURITY.SECURA`

### Examples of Invalid Paths
- `/` or `C:\` (Forbidden legacy notations)
- `[ARS]/CORE/KERNEL` (Incorrect separator: uses `/` instead of `.`)
- `[ARS]..CORE` (Empty component)
- `[ARS].core` (Lowercase characters are normalized to uppercase or rejected)
- `[ARS].CORE..KERNEL` (Consecutive dots)
