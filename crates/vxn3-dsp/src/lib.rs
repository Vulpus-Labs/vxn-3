//! vxn-3's DSP kernels (ADR 0001 §1): generic, allocation-free in use,
//! depending on nothing. Written fresh for vxn-3; ticket 0029 fills it.

mod smooth;

pub use smooth::Smoothed;
