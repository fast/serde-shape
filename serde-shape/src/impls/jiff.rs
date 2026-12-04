// Copyright 2026 FastLabs Developers
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use crate::DeserializeShape;
use crate::DeserializeShapeContext;
use crate::SerializeShape;
use crate::SerializeShapeContext;
use crate::ShapeRef;

macro_rules! string_shape {
    ($($ty:ty),* $(,)?) => {
        $(
            impl SerializeShape for $ty {
                fn serialize_shape_in(_context: &mut SerializeShapeContext) -> ShapeRef {
                    ShapeRef::String
                }
            }

            impl DeserializeShape for $ty {
                fn deserialize_shape_in(_context: &mut DeserializeShapeContext) -> ShapeRef {
                    ShapeRef::String
                }
            }
        )*
    };
}

#[cfg(feature = "jiff02")]
string_shape!(
    jiff02::civil::Date,
    jiff02::civil::DateTime,
    jiff02::civil::ISOWeekDate,
    jiff02::civil::Time,
    jiff02::SignedDuration,
    jiff02::Span,
    jiff02::Timestamp,
    jiff02::Zoned,
);

#[cfg(feature = "jiff1")]
string_shape!(
    jiff1::civil::Date,
    jiff1::civil::DateTime,
    jiff1::civil::ISOWeekDate,
    jiff1::civil::Time,
    jiff1::SignedDuration,
    jiff1::Span,
    jiff1::Timestamp,
    jiff1::ZonedDateTime,
);
