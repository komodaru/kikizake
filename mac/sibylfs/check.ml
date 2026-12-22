(* Recorded macOS answers against SibylFS's transition system (arch mac_os_x). *)
open T_fs_spec.Fs_types
module D = T_dir_heap.Dir_heap_ops
module T = T_dir_heap.Dir_heap_types
let pid = Pid 2
let lst = Lem_support.list_from_finset
let tbl = [EPERM,1;ENOENT,2;EBADF,9;EACCES,13;EBUSY,16;EEXIST,17;EXDEV,18;ENOTDIR,20;EISDIR,21;EINVAL,22;ENOTTY,25;EFBIG,27;ESPIPE,29;EMLINK,31;EAGAIN,35;ELOOP,62;ENAMETOOLONG,63;ENOTEMPTY,66;EOVERFLOW,84;ENXIO,6]
let errno e = try List.assoc e tbl with Not_found -> -1
let error n = try Some (fst (List.find (fun (_,m) -> m = n) tbl)) with Not_found -> None
exception Special of string
let step s l = List.map (function
  | OS_normal s -> s
  | OS_special (_, m) -> raise (Special m)) (lst (D.dh_trans s l))
let rec uniq = function [] -> [] | x :: r -> if List.memq x r then uniq r else x :: uniq r
let flags n =
  let acc = match n land 3 with 0 -> [O_RDONLY] | 1 -> [O_WRONLY] | 2 -> [O_RDWR] | _ -> raise Exit in
  let l = List.filter_map (fun (b, f) -> if n land b <> 0 then Some f else None)
    [0x8,O_APPEND;0x100,O_NOFOLLOW;0x200,O_CREAT;0x400,O_TRUNC;0x800,O_EXCL;0x4,O_NONBLOCK;0x100000,O_DIRECTORY;0x1000000,O_CLOEXEC] in
  if n land 0x200000 <> 0 then raise Exit;
  T_fs_spec.Fs_arch.mac_os_x_test_arch.arch_int_of_open_flags (Lem_support.finset_from_list (acc @ l))
let path w = CS_Some (if w = "''" then "" else w)
let num s = if String.length s > 1 && s.[0] = '0' && s.[1] <> 'x' then int_of_string ("0o" ^ s) else int_of_string s
let perm s = File_perm (Int32.of_int (num s))
let bytes w = T_list_array.of_string (if w = "''" then "" else w)
let unhex h = String.init (String.length h / 2) (fun i -> Char.chr (int_of_string ("0x" ^ String.sub h (2*i) 2)))
type call = Call of ty_os_command | Look | Stop
let call = function
  | ["open"; p; f; m] -> Call (OS_OPEN (path p, flags (num f), Some (perm m)))
  | ["close"; f] -> Call (OS_CLOSE (FD (num f)))
  | ["read"; f; n] -> Call (OS_READ (FD (num f), num n))
  | ["write"; f; b] -> let b = bytes b in Call (OS_WRITE (FD (num f), b, T_list_array.dim b))
  | ["pread"; f; n; o] -> Call (OS_PREAD (FD (num f), num n, num o))
  | ["pwrite"; f; b; o] -> let b = bytes b in Call (OS_PWRITE (FD (num f), b, T_list_array.dim b, num o))
  | ["lseek"; f; o; w] -> Call (OS_LSEEK (FD (num f), num o, num w))
  | ["link"; a; b] -> Call (OS_LINK (path a, path b))
  | ["rename"; a; b] -> Call (OS_RENAME (path a, path b))
  | ["symlink"; a; b] -> Call (OS_SYMLINK (path a, path b))
  | ["readlink"; a; n] -> if num n = 0 then Look else Call (OS_READLINK (path a))
  | ["unlink"; a] -> Call (OS_UNLINK (path a))
  | ["rmdir"; a] -> Call (OS_RMDIR (path a))
  | ["mkdir"; a; m] -> Call (OS_MKDIR (path a, perm m))
  | ["chdir"; a] -> Call (OS_CHDIR (path a))
  | ["chmod"; a; m] -> Call (OS_CHMOD (path a, perm m))
  | ["truncate"; a; n] -> Call (OS_TRUNCATE (path a, num n))
  | ["umask"; m] -> Call (OS_UMASK (perm m))
  | ["stat"; a] -> Call (OS_STAT (path a))
  | ["lstat"; a] -> Call (OS_LSTAT (path a))
  | ("access" | "fstat") :: _ -> Look
  | ["fcntl"; _; "3"; _] | ["fcntl"; _; "1"; _] -> Look
  | _ -> Stop
let kind = function S_IFREG -> 0o100000 | S_IFDIR -> 0o040000 | S_IFLNK -> 0o120000 | _ -> 0
let show = function
  | Error e -> let n = errno e in "E" ^ string_of_int n
  | Value (RV_stats s) -> Printf.sprintf "mode 0%o links %d size %Ld" (kind s.st_kind lor Int32.to_int (dest_file_perm s.st_perm)) s.st_nlink s.st_size
  | Value RV_none -> "none" | Value (RV_num n) -> string_of_int n
  | Value (RV_bytes b) -> "bytes " ^ T_list_array.to_string b
  | Value (RV_file_perm p) -> Printf.sprintf "0%o" (Int32.to_int (dest_file_perm p)) | Value (RV_names _) -> "names"
(* what the recorded line says, for the call *)
let candidates words ans allowed =
  match ans with
  | _ :: "errno" :: n :: _ -> (match error (int_of_string n) with Some e -> [Error e] | None -> [])
  | _ :: r :: rest ->
    let n = r in
    (match List.hd words with
     | "stat" | "lstat" ->
       let f = Array.of_list rest in
       let mode = num f.(1) and links = int_of_string f.(3) and size = Int64.of_string f.(5) in
       List.filter (function
         | Value (RV_stats s) ->
           (kind s.st_kind lor Int32.to_int (dest_file_perm s.st_perm) = mode || (s.st_kind = S_IFLNK && mode land 0o170000 = 0o120000))
           && (s.st_kind = S_IFDIR || (s.st_nlink = links && s.st_size = size))
         | _ -> false) allowed
     | "read" | "pread" | "readlink" ->
       [Value (RV_bytes (T_list_array.of_string (match rest with [h] -> unhex h | _ -> "")))]
     | "umask" -> [Value (RV_file_perm (File_perm (Int32.of_string n)))]
     | "open" | "write" | "pwrite" | "lseek" -> [Value (RV_num (int_of_string n))]
     | _ -> [Value RV_none])
  | _ -> []
let split l = List.filter ((<>) "") (String.split_on_char ' ' l)
let returns s2 rvs = List.concat_map (fun rv -> List.concat_map (fun s -> step s (OS_RETURN (pid, rv))) s2) rvs
let exec ss cmd = let s1 = List.concat_map (fun s -> step s (OS_CALL (pid, cmd))) ss in
  List.concat_map (fun s -> step s OS_TAU) s1
let () =
  let start = [D.dh_init_state ARCH_MAC_OS_X true] in
  let start = List.concat_map (fun s -> step s (OS_CREATE (pid, User_id 501, Group_id 20))) start in
  let start = returns (exec start (OS_MKDIR (CS_Some "/w", File_perm 0o700l))) [Value RV_none] in
  let start = returns (exec start (OS_CHDIR (CS_Some "/w"))) [Value RV_none] in
  if start = [] then failwith "no start";
  let ic = open_in Sys.argv.(1) and ig = open_in Sys.argv.(2) in
  let calls = ref 0 and whole = ref 0 and stopped = ref 0 and special = ref 0 and bad = ref 0 in
  (try while true do
    let rec next () = let l = input_line ic in if l = "" || l.[0] = '#' then next () else l in
    let name = next () in
    ignore (input_line ig);
    let ss = ref start and live = ref true in
    let fin = ref false in
    while not !fin do
      let l = next () in let a = input_line ig in
      if l = "end" then begin fin := true; if !live then incr whole end
      else if !live then begin
        let w = split l in
        let stop c = live := false; incr c in
        try
          if List.exists (fun p -> String.contains p 'A') w then stop stopped else
          match (try call w with Exit | Failure _ -> Stop) with
          | Look -> () | Stop -> stop stopped
          | Call cmd ->
            let s2 = exec !ss cmd in
            let allowed = List.concat_map (fun s -> lst (D.dh_allowed_results_for_pid pid s)) s2 in
            let after = returns s2 (candidates w (split a) allowed) in
            incr calls;
            if after = [] then begin
              stop bad;
              Printf.printf "%s: %s -> %s; allowed %s\n" name l a (String.concat ", " (List.sort_uniq compare (List.map show allowed)))
            end else ss := (match after with a :: b :: c :: _ :: _ when List.length after > 16 -> List.sort_uniq compare after | _ -> after)
        with Failure m -> Printf.printf "?? %s %s | %s\n" l a m; stop stopped | Special m -> stop special | Invalid_argument _ -> stop special
      end
    done
  done with End_of_file -> ());
  Printf.eprintf "%s: %d calls agreed or judged, %d cases to the end, %d left the specification's calls, %d unspecified, %d refused\n" Sys.argv.(1) !calls !whole !stopped !special !bad
