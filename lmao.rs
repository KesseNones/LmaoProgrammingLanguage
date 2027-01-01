//Jesse A. Jones
//Lmao Programming Language, the Spiritual Successor to EcksDee

use std::collections::BTreeMap;
use std::env;
use std::path::Path;
use std::fs::File;
use std::fs::OpenOptions;
use std::io::Read;
use std::io::Write; 
use std::io;
use std::rc::Rc;
mod parser;
use parser::*;
mod state_and_ops;
use state_and_ops::*;

macro_rules! bformat{
    ($($arg:tt)*) => {
        Box::new(format!($($arg)*))
    };
}

//Error string for when var mak and var mut 
// don't have anything on the stack for them.
fn variable_lack_of_args_error(var_action: &str) -> String{
    format!("Variable (var) error! Variable {} needs one \
        item on the stack! None provided!", var_action)
}

//Error string for when loc mak and loc mut 
// don't have anything on the stack for them.
fn local_variable_lack_of_args_error(var_action: &str) -> String{
    format!("Local Variable (loc) error! Local variable {} needs one \
        item on the stack! None provided!", var_action)
}

fn variable_already_exists_error(op_name: &str, name: &str) -> String{
    format!("Variable creation ({}) error! Variable {} already exists! Try deleting it using del!", op_name, name)
}

fn variable_nonexist_error(op: &str, name: &str) -> String{
    format!("Variable ({}) error! Variable {} doesn't exist. Try making it first!", op, name)
}

fn box_free_error(v: Value) -> String{
    format!("Box free error! Unable to free {} because it's not a valid box type to free!", v)
}

fn box_alter_type_error(v1: Value, v2: Value) -> String{
    format!("Box altr error! Second to top of stack must be type MiscBox and top of stack type Value! Attempted values: {} and {}", v1, v2)
}

fn invalid_mutation_error(op_name: &str, v1: Value, v2: Value) -> String{
    format!("Operator ({}) error! Unable to mutate {} to {}, as it is an invalid mutation!", op_name, v1, v2)
}

fn run_stack_op(op: StackOperator, s: &mut Stack) -> 
Result<RetCode, String>
{
    macro_rules! op_match{
        ($(($var:ident, $func:ident)),* $(,)?) => {
            match op{
                $(StackOperator::$var => $func(s),)*            
                //Should never reach this!
                StackOperator::Unknown => Err(should_never_get_here_for_func("run_stack_op")),
            }    
        };
    }
    op_match!{
        (Add, add), (Sub, sub), (Mul, mult), (Div, div), 
        (Mod, modulo), (Pow, power),

        (IsizeMax, max_isize), (UsizeMax, max_usize),

        (I8Max, max_i8), (I16Max, max_i16), (I32Max, max_i32), 
        (I64Max, max_i64), 

        (U8Max, max_u8), (U16Max, max_u16), (U32Max, max_u32), 
        (U64Max, max_u64), 

        (Swap, swap), (Drop, drop), (DropStack, drop_stack), 
        (Rot, rot), (Dup, dup),  

        (Equal, is_equal), (NotEqual, is_not_equal), 
        (GreaterThan, is_greater_than), (LessThan, is_less_than), 
        (GreaterThanEqualTo, is_greater_than_equal_to), 
        (LessThanEqualTo, is_less_than_equal_to), 

        (And, and), (Or, or), (Xor, xor), (Not, not),

        (IsWhitespaceChar, whitespace_detect), 
        (IsAlphaChar, alpha_char_detect), 
        (IsNumChar, num_char_detect),

        (BitOr, bit_or), (BitAnd, bit_and), 
        (BitXor, bit_xor), (BitNot, bit_not), 
        (BitShift, bit_shift), 

        (PrintChar, print_char), (ReadChar, read_char), 

        (LeaveScopeIfTrue, leave_scope_if_true), 
        (TimeUnixNow, time_unix_now), 
        (TimeWait, time_wait),
    }
}

fn run_heap_op(op: HeapOperator, s: &mut Stack, h: &mut Heap) -> 
Result<RetCode, String>
{
    macro_rules! op_match{
        ($(($var:ident, $func:ident)),* $(,)?) => {
            match op{
                $(HeapOperator::$var => $func(s, h),)*            
                //Should never reach this!
                HeapOperator::Unknown => Err(should_never_get_here_for_func("run_heap_op")),
            }    
        };
    }
    op_match!{
        (DeepDup, deep_dup), (Cast, cast_op),

        (StringCompare, string_compare), (Concat, concat),

        (Push, list_push), 

        (I8Pop, pop_i8), 
        (I16Pop, pop_i16), 
        (I32Pop, pop_i32), 
        (I64Pop, pop_i64), 
        (IsizePop, pop_isize), 
        (U8Pop, pop_u8), 
        (U16Pop, pop_u16), 
        (U32Pop, pop_u32), 
        (U64Pop, pop_u64), 
        (UsizePop, pop_usize), 
        (F32Pop, pop_f32),
        (F64Pop, pop_f64),
        (BooleanPop, pop_bool),
        (StringBoxPop, pop_str),
        (ListBoxPop, pop_ls),
        (ObjectBoxPop, pop_obj),
        (MiscBoxPop, pop_misc),

        (NullBoxPop, pop_null),
        (CharPop, pop_char),

        (Fpush, list_front_push), 

        (I8Fpop, fpop_i8), 
        (I16Fpop, fpop_i16), 
        (I32Fpop, fpop_i32), 
        (I64Fpop, fpop_i64), 
        (IsizeFpop, fpop_isize), 
        (U8Fpop, fpop_u8), 
        (U16Fpop, fpop_u16), 
        (U32Fpop, fpop_u32), 
        (U64Fpop, fpop_u64), 
        (UsizeFpop, fpop_usize), 
        (F32Fpop, fpop_f32),
        (F64Fpop, fpop_f64),
        (BooleanFpop, fpop_bool),
        (StringBoxFpop, fpop_str),
        (ListBoxFpop, fpop_ls),
        (ObjectBoxFpop, fpop_obj),
        (MiscBoxFpop, fpop_misc),
        (NullBoxFpop, fpop_null),
        (CharFpop, fpop_char),

        (I8Index, index_i8), 
        (I16Index, index_i16), 
        (I32Index, index_i32), 
        (I64Index, index_i64), 
        (IsizeIndex, index_isize), 
        (U8Index, index_u8), 
        (U16Index, index_u16), 
        (U32Index, index_u32), 
        (U64Index, index_u64), 
        (UsizeIndex, index_usize), 
        (F32Index, index_f32),
        (F64Index, index_f64),
        (BooleanIndex, index_bool),
        (StringBoxIndex, index_str),
        (ListBoxIndex, index_ls),
        (ObjectBoxIndex, index_obj),
        (MiscBoxIndex, index_misc),
        (NullBoxIndex, index_null),
        (CharIndex, index_char),

        (Length, length),

        (IsEmpty, is_empty), (Clear, list_clear), 
        (Contains, list_contains), (ChangeItemAt, change_item_at),

        (ObjAddField, add_field), 

        (ObjGetField, get_field), //<- REMOVE LATER!
        (I8ObjGet, obj_get_i8),
        (I16ObjGet, obj_get_i16),
        (I32ObjGet, obj_get_i32),
        (I64ObjGet, obj_get_i64),
        (ISizeObjGet, obj_get_isize),
        (U8ObjGet, obj_get_u8),
        (U16ObjGet, obj_get_u16),
        (U32ObjGet, obj_get_u32),
        (U64ObjGet, obj_get_u64),
        (USizeObjGet, obj_get_usize),
        (F32ObjGet, obj_get_f32),
        (F64ObjGet, obj_get_f64),
        (CharObjGet, obj_get_char),
        (BooleanObjGet, obj_get_bool),
        (StringBoxObjGet, obj_get_str),
        (ListBoxObjGet, obj_get_ls),
        (ObjectBoxObjGet, obj_get_obj),
        (MiscBoxObjGet, obj_get_misc),
        (NullBoxObjGet, obj_get_null),
        
        (ObjMutField, mut_field), (ObjRemField, remove_field),

        (PrintLine, print_line), (ReadLine, read_line_from_in), 
        (Print, print_string), (Read, read_from_in), 
        (DebugPrintHeap, debug_heap_print),
        (DebugPrintStack, debug_stack_print), 

        (FileWrite, write_data_to_file), 
        (FileRead, read_data_from_file), 
        (FileCreate, create_file_based_on_string), 
        (FileRemove, delete_file_based_on_string), 
        (FileExists, file_exists),

        (QueryType, query_type), 
        (ThrowCustomError, throw_custom_error), (GetArgs, get_args), 
        (IsValidBox, is_valid_box), 
    }
}

fn invalid_stack_top_for_if(v: Value) -> String{
    format!("Top of stack needs to be type Boolean \
        for effective If branching to occur! \
        Attempted value: {}", v)
}

fn invalid_top_of_stack_for_loop(v: Value) -> String{
    format!("Top of stack needs \
        to be of type Boolean \
        to determine if While loop needs \
        to run/run again! Attempted value: {}", v)
}

fn func_already_defined(name: &str) -> String{
    format!("Function \"{}\" is already defined!", name)
}

fn func_not_defined(name: &str) -> String{
    format!("Function \"{}\" is not defined! \
        Try defining it using func def !", name)
}

//Performs semantic checks before runtime 
//on the AST using virtual data structures.
fn pre_runtime_check(
    ast: &ASTNode, 
    file: &FileInfo, 
    mut token_index: usize,
    starter_vs: Option<&VirtualVars>
) 
-> Result<(usize, VirtualVars), Box::<String>>{
    let mut s = VirtualStack::new(); 
    let mut vs;
    if let Some(st) = starter_vs{
        vs = st.clone();
    }else{
        vs = VirtualVars::new();
    }
    vs.increase_scope();

    let mut deferred: Option<Vec<Rc<DeferData>>> = None;
    let mut err: Option<Box<String>> = None; 

    macro_rules! err_break{
        ($err:expr) => {
            err = Some(bformat!("{}", file.err_str_tok(&$err, token_index))); break;    
        };
    }

    match ast{
        ASTNode::Expression(nodes) => {
            for node in nodes.iter(){
                match node{
                    ASTNode::Val(v) => {
                        let vval = VirtualStackValue::val_to_virt(*v);
                        s.push(vval);
                    },
                    ASTNode::HeapVal(hv) => {
                        let vval = VirtualStackValue::heap_to_virt(hv);
                        s.push(vval);
                    },
                    ASTNode::Sop(id) => {
                        if let Some(e) = check_stack_op(*id, &mut s){
                            err_break!{e}
                        }
                    },
                    ASTNode::Hop(id) => {
                        if let Some(e) = check_heap_op(*id, &mut s){
                            err_break!{e}
                        }
                    },
                    //REMOVE CATCH-ALL LATER!
                    _ => {},
                }
                token_index += 1;
            }
        },
        _ => {err = Some(Box::new("Should never get to this point in running!".to_string()))},
    }
    
    if let (Some(def), None) = (deferred, &err){
        for expr in def.iter().rev(){
            let expr_res = 
            pre_runtime_check(
                &expr.body, file, 
                expr.start_token_index + 1, Some(&vs)
            );

            match expr_res{
                Ok((_, vs_prime)) => vs = vs_prime,
                Err(e) => {
                    err = Some(bformat!("{}", file.err_str_tok(&e, expr.start_token_index)));
                    break;
                },
            }
        }
    }    

    vs.decrease_scope();
    if let Some(error) = err{
        Err(error)
    }else{
        Ok((token_index, vs))
    }
}

//Iterates recursively through the AST and effectively runs the program doing so.
fn run_program(ast: &ASTNode, s: &mut Stack, h: &mut Heap, 
vars: &mut Variables, fns: &mut Functions, file: &FileInfo, 
mut token_index: usize) -> Result<(RetCode, usize), Box::<String>>
{
    let mut deferred: Option<Vec<Rc<DeferData>>> = None;
    let mut res: Result<(RetCode, usize), Box<String>> = 
        Ok((RetCode::Normal, token_index)); 
    vars.add_frame();
    s.add_frame();

    macro_rules! err_break{
        ($err:expr) => {
            res = Err(bformat!("{}", file.err_str_tok(&$err, token_index))); break;    
        };
    }

    match ast{
        ASTNode::Expression(nodes) => {
            for node in nodes.iter(){
                match node{
                    ASTNode::Val(v) => s.push(*v),
                    ASTNode::HeapVal(hv) => s.push(h.insert_to_heap(*hv.clone())),
                    ASTNode::Sop(id) => {
                        match run_stack_op(*id, s){
                            Ok(RetCode::Normal) => (),
                            Ok(RetCode::LeavingScopeEarly) => {
                                res = Ok((RetCode::LeavingScopeEarly, token_index));
                                break;
                            },
                            Err(e) => {err_break!{e}},
                        }                                    
                    },
                    ASTNode::Hop(id) => {
                        if let Err(e) = run_heap_op(*id, s, h){
                            err_break!{e}
                        }
                    },
                    ASTNode::VariableMak(data) => {
                        if let Some(v) = s.pop(){
                            if !vars.mak_var(data.num, v){
                                err_break!{variable_already_exists_error("var mak", &data.name)}
                            }
                        }else{
                            err_break!{variable_lack_of_args_error("creation (mak)")}
                        }
                        token_index += 3;
                    }, 
                    ASTNode::VariableGet(data) => {
                        if let Some(v) = vars.get_var(data.num){
                            s.push(v);
                        }else{
                            err_break!{variable_nonexist_error("var get", &data.name)}
                        }
                        token_index += 3;
                    },
                    ASTNode::VariableMut(data) => {
                        if let Some(new_v) = s.pop(){
                            match vars.mut_var(data.num, new_v){
                                0 => (),    
                                1 => {
                                    err_break!{variable_nonexist_error("var mut", &data.name)}
                                },
                                2 => {
                                    let old_v = vars.get_var(data.num).unwrap();
                                    err_break!{invalid_mutation_error("var mut", old_v, new_v)}    
                                },
                                _ => {err_break!{should_never_get_here_for_func("var mut")}}
                            }
                        }else{
                            err_break!{variable_lack_of_args_error("mutation (mut)")}
                        }
                        token_index += 3;
                    },
                    ASTNode::VariableDel(data) => {
                        let name = &data.name;
                        if !vars.del_var(data.num){
                            err_break!{variable_nonexist_error("var del", &data.name)}
                        }
                        token_index += 3;
                    },
                    ASTNode::BoxFree => {
                        if let Some(v) = s.pop(){
                            if !h.free_heap_cell(v){
                                err_break!{box_free_error(v)}
                            }
                        }else{
                            err_break!{needs_n_args_only_n_provided("box free", "One", "none")}
                        }
                        token_index += 2;
                    },
                    ASTNode::BoxNull => {
                        s.push(Value::NULLBox);
                        token_index += 2;
                    },
                    ASTNode::BoxMake => {
                        if let Some(v) = s.pop(){
                            let prim = HeapValue::Primitive(v);
                            s.push(h.insert_to_heap(prim));
                        }else{
                            err_break!{needs_n_args_only_n_provided("box make", "One", "none")}
                        }
                        token_index += 2;
                    },
                    ASTNode::BoxOpen => {
                        match s.pop(){
                            Some(Value::MiscBox(bn)) => {
                                let mbx = Value::MiscBox(bn);
                                if let Some(HeapValue::Primitive(v)) = 
                                h.get_heap_ref(mbx)
                                {
                                    s.push(*v);    
                                }else{
                                    err_break!{bad_box_error("box open", mbx, Value::NULLBox, false)}
                                }                        
                            },
                            Some(v) => {
                                err_break!{format!("Box open error!\
                                     Top of stack must be type MiscBox! \
                                    Attempted value: {}", v)}
                            },
                            None => {
                                err_break!{needs_n_args_only_n_provided("box open", "One", "none")}
                            }
                        }
                        token_index += 2;
                    },
                    ASTNode::BoxAlter => {
                        match s.pop2(){
                            (Some(Value::MiscBox(bn)), Some(new_v)) => {
                                let mbx = Value::MiscBox(bn);
                                if let Some(HeapValue::Primitive(old_v)) = 
                                h.get_heap_ref_mut(mbx)
                                {
                                    if is_valid_mutation(*old_v, new_v){
                                        *old_v = new_v;
                                    }else{
                                        err_break!{invalid_mutation_error("box altr", *old_v, new_v)}
                                    }
                                }else{
                                    err_break!{bad_box_error("box altr", mbx, Value::NULLBox, false)}
                                }
                            },
                            (Some(a), Some(b)) => {
                                err_break!{box_alter_type_error(a, b)}
                            },
                            (None, Some(_)) => {
                                err_break!{needs_n_args_only_n_provided("box altr", "Two", "only one")}
                            },
                            (None, None) => {
                                err_break!{needs_n_args_only_n_provided("box altr", "Two", "none")}
                            },
                            _ => {err_break!{should_never_get_here_for_func("box altr")}},
                        }
                        token_index += 2;
                    },
                    ASTNode::If(data) => {
                        match s.pop(){
                            Some(Value::Boolean(b)) => {
                                let branches = [&data.if_false, &data.if_true];
                                let offsets: [usize; 2] = [data.if_token_count + 1, 1];
                                let branch_res = 
                                run_program(branches[b as usize], s, h, 
                                vars, fns, file, token_index + offsets[b as usize]);

                                match branch_res{
                                    Ok(_) => {
                                        token_index += 
                                        data.if_token_count + data.else_token_count;
                                    }
                                    Err(e) => {err_break!{e}}
                                }
                            },
                            Some(v) => { err_break!{invalid_stack_top_for_if(v)} },
                            None => {err_break!{needs_n_args_only_n_provided("if", "One", "none")}}
                        }
                    },
                    ASTNode::While(data) => {
                        let mut body_ran = false;
                        loop {
                            let fetch_res: Option<Value>;
                            if !body_ran{
                                fetch_res = s.pop();
                            }else{
                                fetch_res = s.get_prev_top();
                            }

                            match fetch_res{
                                Some(Value::Boolean(b)) => {
                                    if b{
                                        let body_res = 
                                        run_program(&data.body, s, h, vars, fns, file, token_index + 1);
                                        body_ran = true;

                                        match body_res{
                                            Ok((RetCode::Normal, _)) => (),
                                            Ok((RetCode::LeavingScopeEarly, _)) => {
                                                break;    
                                            },
                                            Err(e) => {err_break!{e}},
                                        }
                                    }else{
                                        break;
                                    }
                                },
                                Some(v) => { err_break!{invalid_top_of_stack_for_loop(v)} },
                                None => {err_break!{needs_n_args_only_n_provided("while", "One", "none")}},
                            }
                        }
                        //If the loop had an error, break out of the main loop.
                        if let Err(_) = res {break;}
                    
                        token_index += data.token_count;
                    },
                    ASTNode::FunctionDefine(data) => {
                        let name = data.name.as_str();
                        if !fns.func_def(name, data.clone()){
                            err_break!{func_already_defined(name)}
                        }
                        token_index = token_index + 2 + data.body_token_count;        
                    },
                    ASTNode::FunctionCall(name) => {
                        match fns.get_data(name){
                            Some(call_data) => {
                                let bod_res = run_program(
                                    &call_data.bod, s, h, 
                                    vars, fns, &call_data.f_file_info, 
                                    call_data.start_token_index
                                );

                                match bod_res{
                                    Ok(_) => token_index += 3,
                                    Err(e) => {err_break!{e}}
                                }
                            },
                            None => { err_break!{func_not_defined(name)} }, 
                        };
                    },
                    ASTNode::LocVarMak(data) => {
                        if let Some(v) = s.pop() {
                            if !vars.mak_loc(data.num, v){
                                err_break!{variable_already_exists_error("loc mak", &data.name)}
                            }
                        }else{
                            err_break!{local_variable_lack_of_args_error("creation (mak)")}
                        }
                        token_index += 3;
                    },
                    ASTNode::LocVarGet(data) => {
                        if let Some(v) = vars.get_loc(data.num){
                            s.push(v);
                        }else{
                            err_break!{variable_nonexist_error("loc get", &data.name)}    
                        }
                        token_index += 3;
                    },
                    ASTNode::LocVarMut(data) => {
                        if let Some(new_v) = s.pop(){
                            match vars.mut_loc(data.num, new_v){
                                0 => (),
                                1 => {
                                    err_break!{variable_nonexist_error("loc mut", &data.name)}
                                },
                                2 => {
                                    let old_v = vars.get_loc(data.num).unwrap();    
                                    err_break!{invalid_mutation_error("loc mut", old_v, new_v)}
                                },
                                _ => {err_break!{should_never_get_here_for_func("var mut")}}
                            }    
                        }else{
                            err_break!{local_variable_lack_of_args_error("mutation (mut)")}
                        }
                        token_index += 3;
                    },
                    ASTNode::AttErr(data) => {
                        let att_res = 
                        run_program(&data.att, s, h, vars, fns, file, token_index + 1);

                        match att_res{
                            Ok(_) => {
                                token_index += 
                                data.att_token_count + data.err_token_count
                            },
                            Err(e1) => {
                                s.push(h.insert_to_heap(HeapValue::String(*e1)));
                                
                                let err_res = 
                                run_program(&data.err, s, h, vars, fns,
                                file, token_index + 1 + data.att_token_count);

                                match err_res{
                                    Ok(_) => {
                                        token_index += 
                                        data.att_token_count + data.err_token_count
                                    },
                                    Err(e2) => {
                                        err_break!{e2}
                                    },
                                }
                                    
                            },
                        }
                    },
                    ASTNode::Defer(data) => {
                        if let Some(def) = &mut deferred{
                            def.push(Rc::clone(data));
                        }else{
                            deferred = Some(vec![Rc::clone(data)]);
                        }
                        token_index += data.token_count;
                    },
                    ASTNode::CastTo(data_type) => {
                        match cast_fan_op(s, h, *data_type)
                        {
                            Ok(_) => (),
                            Err(e) => {err_break!{e}},
                        }
                        token_index += 2;
                    },
                    ASTNode::File(f_data) => {
                        match run_program(&f_data.program, s, h, vars, 
                        fns, &f_data.file, 0){
                            Ok(_) => (),
                            Err(e) => {err_break!{e}},
                        }
                    },
                    _ => {},
                }
                token_index += 1;
            }
        },
        _ => {res = Err(Box::new("Should never get to this point in running!".to_string()))},
    }
    
    if let (Some(def), Ok(_)) = (deferred, &res){
        for expr in def.iter().rev(){
            let expr_res = 
            run_program(&expr.body, s, h, vars, fns, 
            file, expr.start_token_index + 1);
            
            if let Err(e) = expr_res{
                res = Err(bformat!("{}", file.err_str_tok(&e, expr.start_token_index)));
                break;
            }
        }
    }    

    s.remove_frame();
    vars.remove_frame();
    if let Ok(code_and_idx) = res{
        Ok((code_and_idx.0, token_index))
    }else{
        res
    }
}

//Given an input program string and args, 
// parses and runs the entire program!
// It returns either the state generated by the program or an error string.
fn run_prog_from_str(argv: &Vec<String>, program_string: String,
prev_state: Option<(Stack, Heap, Variables, Functions)>
) -> 
(Result<(RetCode, usize), Box<String>>, Stack, Heap, Variables, Functions)
{
    //Clones previous state to be used in run_program, or makes new one.
    let (mut s, mut h, mut vs, mut fs);
    if let Some((ps, ph, pvs, pfs)) = prev_state{
        (s, h, vs, fs) = 
        (ps.clone(), ph.clone(), pvs.clone(), pfs.clone());    
    }else{
        (s, h, vs, fs) = 
        (Stack::new(), Heap::new(), Variables::new(), 
        Functions::new());
    }
    
    //Kicks back a parse error with the state 
    // or runs the program and updates the state.
    match parse_string_to_ast(&argv, program_string){
        Ok(ast) => {
            if let ASTNode::File(data) = ast{
                if let Err(e) = 
                    pre_runtime_check(
                        &data.program, 
                        &data.file, 
                        0,
                        None
                    )
                {
                    (Err(e), s, h, vs, fs) 
                }else{
                    let res = run_program(&data.program, &mut s, &mut h, 
                    &mut vs, &mut fs, &data.file, 0);
                    (res, s, h, vs, fs)
                }
            }else{
                let e = Err(bformat!("Parsing error! Top level of AST must be type File! Received node: {}", ast));
                (e, s, h, vs, fs)
            }
        },
        Err(e) => (Err(bformat!("{}", e)), s, h, vs, fs)
    }
}

fn main(){
    //Creates argv and argc for finding file paths and stuff.
    let argv: Vec<String> = env::args().collect();
    let argc = argv.len();

    //Reads in data from file or from stdin, 
    // depending on inputs or lack thereof.
    if argc > 1{
        //If regular file name is given, run the program from file.
        // Otherwise activate the REPL.
        if argv[1] != "--repl"{
            //Used to hold a string read in from an input file.
            let mut file_string = String::new();
            let file_path = Path::new(&argv[1]);
            let file_name = file_path.display();

            let mut code_file = match File::open(&file_path){
                Ok(f) => f,
                Err(reason) => panic!("Unable to open Lmao file {} for parsing because {}", file_name, reason),
            };

            match code_file.read_to_string(&mut file_string){
                Ok(_) => {},
                Err(reason) => panic!("Unable to read Lmao file {} because {}", file_name, reason),
            }

            let (res, _, _, _, _) = 
            run_prog_from_str(&argv, file_string, None);

            match res{
                Ok(_) => (),
                Err(e) => println!("{}", e),
            }
        }else{
            let mut source_code: BTreeMap<usize, String> = BTreeMap::new();            
            let mut source_included = false;
            let mut print_stack = true;
            let sep_str = "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~";
            println!("Lmao REPL:\n{}", sep_str);
            let mut single_line_prog_str = String::new();
            let mut command_str = String::new();
            loop{
                println!("Enter code or command below:\n{}", sep_str);
                io::stdin().read_line(&mut single_line_prog_str).expect("FAILED TO READ!");

                //Sees if there's a valid command contained by the first token.    
                //Executes if so else treats like normal single-line program.
                for c in single_line_prog_str.chars(){
                    if !c.is_whitespace(){
                        command_str.push(c);
                    }else{
                        break;    
                    }    
                }

                //Given the command string, executes the command.
                if command_str == "EXIT"{
                    break;
                }

                //Running source code.
                if command_str == "RUN"{
                    let mut source_string = String::new();
                    for kv in source_code.iter(){
                        source_string.push_str(&format!("{}", kv.1));
                    }

                    println!("\n{}\nProgram result:\n", sep_str);
                    let (res, mut s, mut h, _, _) = 
                    run_prog_from_str(&argv, source_string, None);
                    match res{
                        Ok(_) => {
                            if print_stack{
                                debug_stack_print(&mut s, &mut h)
                                .expect("FAILED TO PRINT STACK!");    
                            }
                        },
                        Err(e) => println!("{}", e),
                    }
                    command_str.clear();
                    single_line_prog_str.clear();
                    continue;
                }

                //Code line case.
                if command_str.len() > 1 && 
                    command_str.chars().nth(0).unwrap() == 'L' &&
                    command_str.chars().nth(1).unwrap() != 'I' &&
                    command_str.chars().nth(1).unwrap() != 'O' 
                {
                    let mut code_str = String::new();
                    let mut i = 0;
                    for c in single_line_prog_str.chars(){
                        if i >= command_str.len(){
                            code_str.push(c)    
                        }
                        i += 1;    
                    }    
                    let mut is_first = true;    
                    let mut line_num_str = String::new();
                    for c in command_str.chars(){
                        if !is_first{
                            line_num_str.push(c)
                        }
                        is_first = false;
                    }
                    match line_num_str.parse::<usize>(){
                        Ok(n) => {
                            if code_str.len() > 2{
                                source_code.insert(n, code_str);    
                            }else{
                                source_code.remove(&n);
                            }
                        },
                        Err(_) => println!("Error! Invalid line number provided! Attempted line number: {}", line_num_str),
                    }
                    command_str.clear();
                    single_line_prog_str.clear();
                    continue;
                }
                
                //INCLUDE command makes source code part of line code 
                // or disables it.
                if command_str == "INCLUDE"{
                    let en_or_dis = ["disabled", "enabled"];
                    source_included = !source_included;
                    println!("Source code inclusion {}.", en_or_dis[source_included as usize]);
                                        
                    command_str.clear();
                    single_line_prog_str.clear();
                    continue;
                }

                //STACK command toggles the printing of the stack.
                if command_str == "STACK"{
                    let en_or_dis = ["disabled", "enabled"];
                    print_stack = !print_stack;
                    println!("Stack printing {}.", en_or_dis[print_stack as usize]);
                                        
                    command_str.clear();
                    single_line_prog_str.clear();
                    continue;
                    
                }

                //Resets the state of the REPL, 
                // clearing source code and resetting bools.
                if command_str == "NEW"{
                    println!("REPL State Reset!");    
                    command_str.clear();
                    single_line_prog_str.clear();
                    source_code.clear();
                    source_included = false;
                    print_stack = true;
                    continue;
                }
        
                //LIST command lists the source code.
                if command_str == "LIST"{
                    println!("Current Written Program:\n{}", sep_str);    
                    for kv in source_code.iter(){
                        print!("{} {}", kv.0, kv.1);
                    }
    
                    command_str.clear();
                    single_line_prog_str.clear();
                    continue;
                }

                if command_str == "SAVE"{
                    let mut file_name = String::new();
                    print!("Enter file name: ");
                    io::stdout().flush().expect("FAILED TO FLUSH");
                    io::stdin().read_line(&mut file_name).expect("FAILED TO READ");    

                    file_name.pop().unwrap();
                    let save_path = Path::new(&file_name);
                    match OpenOptions::new().write(true).truncate(true).create(true).open(save_path)
                    {
                        Ok(mut file) => {
                            let mut string_to_write = String::new();
                            for kv in source_code.iter(){
                                string_to_write.push_str(kv.1);
                            }
                            match file.write_all(string_to_write.as_bytes()){
                                Ok(_) => println!("File {} written successfully!", file_name),
                                Err(reason) => {
                                    println!("Failed to save to file {} because {}", file_name, reason);
                                    
                                },
                            }
                        },
                        Err(reason) => println!("Failed to open file {} for saving because {}", file_name, reason),
                    }

                    command_str.clear();
                    single_line_prog_str.clear();
                    continue;
                }

                if command_str == "LOAD"{
                    let mut file_name = String::new();
                    let mut line_mul_str = String::new();

                    print!("Enter file name: ");
                    io::stdout().flush().expect("FAILED TO FLUSH");
                    io::stdin().read_line(&mut file_name).expect("FAILED TO READ");    
                    file_name.pop().unwrap();
        
                    print!("Enter line number multiple (default=1): ");
                    io::stdout().flush().expect("FAILED TO FLUSH");
                    io::stdin().read_line(&mut line_mul_str).expect("FAILED TO READ");    
                    line_mul_str.pop().unwrap();
    
                    //Goes with default value of 1 if invalid number is provided.
                    let line_number_mul: usize = line_mul_str.parse().unwrap_or(1);

                    //Reads in hashmap and overwrites old source code contents with new ones.
                    match OpenOptions::new().read(true).open(Path::new(&file_name)){
                        Ok(mut file) => {
                            let mut read_source = String::new();
                            match file.read_to_string(&mut read_source) {
                                Ok(_) => {
                                    println!("Successfully read in file {}", file_name);
                                    source_code.clear();
                                    let mut line_num: usize = 1;
                                    for line in read_source.split("\n").into_iter(){
                                        if line.len() > 0{
                                            source_code.insert(line_num * line_number_mul, format!("{}\n", line));
                                        }
                                        line_num += 1;    
                                    }    
                                }
                                Err(reason) => println!("Failed to read file {} because {}", file_name, reason),    
                            }
                        },
                        Err(reason) => {
                            println!("Failed to open file {} for reading because {}", file_name, reason);
                        }    
                    }
                    
                    command_str.clear();
                    single_line_prog_str.clear();
                    continue;
                }

                println!("\n{}\nProgram result:\n", sep_str);
                if source_included{
                    let mut code_with_include = String::new();
                    for kv in source_code.iter(){
                        code_with_include.push_str(&format!("{}", kv.1));
                    }    
                    code_with_include.push_str(&single_line_prog_str);
                    single_line_prog_str = code_with_include;
                }
                let (res, mut s, mut h, _, _) = 
                run_prog_from_str(&argv, single_line_prog_str.clone(), None);

                match res{
                    Ok(_) => {
                        if print_stack{
                            debug_stack_print(&mut s, &mut h)
                            .expect("FAILED TO PRINT STACK!");        
                        }
                    },
                    Err(e) => println!("{}", e),
                }
                single_line_prog_str.clear();
                command_str.clear();
            }
        }
    }else{
        let sep_str = "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~";
        let mut program_string = String::new();
        println!("Enter Lmao code below:\n{}", sep_str);
        io::stdin().read_to_string(&mut program_string)
            .expect("Stdin read error! Failed to read from stdin!");
        println!("\n{}\nProgram result:\n", sep_str);

        let (res, _, _, _, _) = 
        run_prog_from_str(&argv, program_string, None);

        match res{
            Ok(_) => (),
            Err(e) => println!("{}", e),
        }
    }

}
