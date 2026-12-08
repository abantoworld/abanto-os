# ABANTO Root Space (ARS) Path Grammar

**Document Version:** 1.0.0-GRAMMAR  
**Status:** Formal BNF Specification  

```ebnf
Path            ::= RootComponent ( "." Component )*
RootComponent   ::= "[ARS]"
Component       ::= [A-Z0-9] [A-Z0-9_-]*
```
