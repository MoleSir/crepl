use std::{
    ffi::{CStr, CString}, 
    os::{raw::c_void, unix::ffi::OsStrExt}, 
    path::Path
};

use libffi::low::CodePtr;

use crate::parse::Value;

pub struct DynLibrary {
    pub dlib: *mut c_void,
}

impl DynLibrary {
    pub fn open<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        unsafe {
            let path = path.as_ref();
            let path_c = CString::new(path.as_os_str().as_bytes())?;

            let dlib = libc::dlopen(path_c.as_ptr(), libc::RTLD_NOW);
            if dlib.is_null() {
                let msg = CStr::from_ptr(libc::dlerror());
                Err(anyhow::anyhow!("{}", msg.to_str().expect("to str")))?
            }

            Ok(Self { dlib })
        }
    }

    pub fn get_func(&self, name: &str) -> anyhow::Result<CodePtr> {
        unsafe {
            let name_c = CString::new(name.to_string())?;
            let obj = libc::dlsym(self.dlib, name_c.as_ptr());
            Ok(CodePtr(obj))
        }
    }

    #[allow(static_mut_refs)]
    pub fn call(&self, func_name: &str, mut args: Vec<Value>) -> anyhow::Result<()> {
        unsafe {
            // prepare args
            let mut args_type = args.iter()
                .map(|v| match v {
                    Value::Int(_) => &mut libffi::low::types::sint32 as *mut _,
                    Value::String(_) => &mut libffi::low::types::pointer as *mut _,
                })
                .collect::<Vec<_>>();

            let string_ptrs: Vec<*const std::os::raw::c_char> = args.iter()
                .filter_map(|v| {
                    if let Value::String(s) = v {
                        Some(s.as_ptr())
                    } else {
                        None
                    }
                })
                .collect();

            let mut string_iter = string_ptrs.iter();

            let mut args_value = args.iter_mut()
                .map(|v| match v {
                    Value::Int(v) => v as *mut i32 as *mut c_void,
                    Value::String(_) => {
                        let ptr_to_char_star = string_iter.next().unwrap();
                        ptr_to_char_star as *const _ as *mut c_void
                    }
                })
                .collect::<Vec<_>>();

            // get function
            let func = self.get_func(&func_name)?;
        
            // call
            let mut cif = libffi::low::ffi_cif::default();

            if let Err(e) = libffi::low::prep_cif(
                &mut cif as *mut libffi::low::ffi_cif, 
                libffi::low::ffi_abi_FFI_DEFAULT_ABI, 
                args.len(),
                &mut libffi::low::types::void, 
                args_type.as_mut_ptr()
            ) {
                Err(anyhow::anyhow!("{e:?}"))?
            }

            libffi::low::call::<()>(
                &mut cif as *mut libffi::low::ffi_cif,
                func,
                args_value.as_mut_ptr()
            );
        }

        Ok(())
    }
     
}

