export interface SocketEntry {
  id: string;
  protocol: string;
  local_addr: string;
  local_port: number;
  remote_addr: string | null;
  remote_port: number | null;
  state: string;
  pid: number | null;
  process_start_time: number | null;
  process_name: string;
  display_context: string;
  exe_path: string | null;
  user: string | null;
  is_elevated: boolean;
  is_protected_unknown: boolean;
  icon_key: string | null;
  security_level: 'safe' | 'warning' | 'danger';
  security_reasons: string[];
}

export interface PinnedTarget {
  protocol: string;
  local_port: number;
  process_name: string;
}

export interface AppConfig {
  pinned_targets: PinnedTarget[];
  allowlisted_exes: string[];
  global_shortcut: string;
  security_mode_enabled: boolean;
}

export interface AppError {
  code: string;
  message: string;
}
