use crate::property::PresentationProperty;
use crate::unknown_method::UnknownMethod;
use glib::Variant;
use gtk4::gio::DBusMethodInvocation;
use smearor_commons_contract::well_known::ERROR_INVALID_ARGS;
use smearor_presentation::PresentationBackend;
use std::str::FromStr;

/// A method declared by `io.smearor.Presentation1` (see
/// `io.smearor.Presentation1.xml`). Every writable property `X` is
/// reachable through a `SetX`/`GetX` method pair; read-only
/// properties declare only the `GetX` half.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PresentationMethod {
    /// `SetX(v value)` - applies `value` to writable property `X`,
    /// e.g. `SetMode`, `SetExclusiveZone`.
    Set(PresentationProperty),
    /// `GetX() -> (v value)` - returns property `X`'s current value.
    Get(PresentationProperty),
}

impl PresentationMethod {
    /// Dispatches the call against `backend` and replies on
    /// `invocation`. Parameter mismatches, writes to read-only
    /// properties and writes to properties the backend does not
    /// declare are answered with `org.freedesktop.DBus.Error.InvalidArgs`.
    pub(crate) fn dispatch(&self, backend: &dyn PresentationBackend, parameters: &Variant, invocation: DBusMethodInvocation) {
        match self {
            Self::Set(property) => {
                let valid = property.is_writable() && parameters.n_children() == 1 && property.set(backend, &parameters.child_value(0));
                if valid {
                    invocation.return_value(None);
                } else {
                    self.invalid_args(invocation);
                }
            }
            Self::Get(property) => {
                let result = Variant::tuple_from_iter([property.variant(backend)]);
                invocation.return_value(Some(&result));
            }
        }
    }

    /// Replies `InvalidArgs` with this method's expected signature.
    fn invalid_args(&self, invocation: DBusMethodInvocation) {
        let hint = match self {
            Self::Set(_) => "expected (value) on a writable property",
            Self::Get(_) => "expected ()",
        };
        invocation.return_dbus_error(ERROR_INVALID_ARGS, hint);
    }
}

impl FromStr for PresentationMethod {
    type Err = UnknownMethod;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        name.strip_prefix("Set")
            .and_then(|property| {
                PresentationProperty::from_str(property)
                    .ok()
                    .filter(PresentationProperty::is_writable)
                    .map(Self::Set)
            })
            .or_else(|| {
                name.strip_prefix("Get")
                    .and_then(|property| PresentationProperty::from_str(property).ok().map(Self::Get))
            })
            .ok_or_else(|| UnknownMethod(name.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::PresentationMethod;
    use crate::property::PresentationProperty;
    use std::str::FromStr;

    #[test]
    fn parses_declared_method_names() {
        assert_eq!(PresentationMethod::from_str("SetMode"), Ok(PresentationMethod::Set(PresentationProperty::Mode)));
        assert_eq!(PresentationMethod::from_str("GetMode"), Ok(PresentationMethod::Get(PresentationProperty::Mode)));
        assert_eq!(
            PresentationMethod::from_str("SetExclusiveZone"),
            Ok(PresentationMethod::Set(PresentationProperty::ExclusiveZone))
        );
        assert_eq!(PresentationMethod::from_str("GetIsLayer"), Ok(PresentationMethod::Get(PresentationProperty::IsLayer)));
    }

    #[test]
    fn rejects_unknown_method_names() {
        assert!(PresentationMethod::from_str("set_mode").is_err());
        assert!(PresentationMethod::from_str("SetFoo").is_err());
        assert!(PresentationMethod::from_str("").is_err());
    }
}
