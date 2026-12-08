# ABANTO OS — ETERNITY-X v1.3 SECURA CAPABILITY ENFORCEMENT
## Object Identity, Cryptographic Validation, Rights Attenuation & Revocation

**Document Version:** 1.0.0-SECURA  
**Milestone:** v1.3  
**Status:** Authoritative Capability Security Specification  

---

## 1. CAPABILITY TOKEN ARCHITECTURE

In ETERNITY-X, access to sensitive kernel objects and hardware resources is governed by the **SECURA Engine**. Programs cannot reference kernel resources by raw integer IDs or pointers; instead, they present a structured, kernel-signed `SecuraToken`:

```rust
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SecuraToken {
    pub object_id: u64,       // Target resource identifier
    pub rights_mask: u32,     // Permitted operations bitmask
    pub generation: u32,      // Monotonically increasing revocation counter
    pub signature: u64,       // Kernel cryptographic integrity signature
}
```

### 1.1 Rights Bitmask
- `RIGHT_READ` (`0x0001`): Read access to object state.
- `RIGHT_WRITE` (`0x0002`): Mutation access to object state.
- `RIGHT_EXEC` (`0x0004`): Execution / invocation privilege.
- `RIGHT_DELEGATE` (`0x0008`): Authority to derive attenuated tokens.
- `RIGHT_REVOKE` (`0x0010`): Authority to invalidate object generation.

---

## 2. KERNEL CRYPTOGRAPHIC VALIDATION

### 2.1 Unforgeable Signature Generation
The kernel generates token signatures using a sovereign master secret key `K_MASTER` and a 64-bit SipHash/FNV cryptographic mixing function:

$$\text{Sig} = \text{Mix64}(K_{\text{MASTER}}, \text{object\_id} \oplus \text{rights\_mask} \oplus (\text{generation} \ll 32))$$

If user code modifies `rights_mask` or `object_id`, the recalculated signature will not match `token.signature`, and the kernel rejects the operation with `ERR_CAP_DENIED (-3)`.

### 2.2 Generation-Based Revocation
The kernel maintains an internal array of active generation numbers:
$$\text{ObjectRegistry}[\text{object\_id}].\text{current\_generation}$$

Validation Algorithm:
1. Recalculate signature; reject if signature mismatch.
2. Verify token generation against kernel registry:
   $$\text{token.generation} == \text{ObjectRegistry}[\text{object\_id}].\text{current\_generation}$$
   If the generation is stale, the token is revoked!
3. Verify requested right:
   $$(\text{token.rights\_mask} \ \& \ \text{requested\_right}) \neq 0$$

### 2.3 Rights Attenuation
A holder of a token with `RIGHT_DELEGATE` can derive a new token with a subset of rights:
$$\text{NewRights} = \text{token.rights\_mask} \ \& \ \text{requested\_subset}$$
The kernel calculates a valid signature for the attenuated token. A user can never escalate permissions beyond the parent token.
