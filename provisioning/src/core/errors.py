class ProvisionError(Exception):
    """An expected provisioning failure."""


class PreconditionError(ProvisionError):
    """The request or current state prevents the operation."""


class ManifestError(PreconditionError):
    """A resource declaration or selection is invalid."""


class OwnershipConflict(PreconditionError):
    """A change would conflict with existing state or resource ownership."""


class HostError(PreconditionError):
    """The host can't satisfy a provisioning requirement."""


class ReceiptError(PreconditionError):
    """An existing receipt cannot be interpreted safely."""


class ArtifactError(ProvisionError):
    """A release artifact failed validation."""


class VerificationError(ProvisionError):
    """The observed resource differs from its declared state."""
