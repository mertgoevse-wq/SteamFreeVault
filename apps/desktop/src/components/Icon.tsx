import type { LucideIcon } from 'lucide-react';
import {
  Activity,
  AlertTriangle,
  Archive,
  Bell,
  CheckSquare,
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  Clock,
  Compass,
  Database,
  Download,
  ExternalLink,
  FileJson,
  FileSpreadsheet,
  FolderArchive,
  Gift,
  Globe,
  HardDrive,
  HelpCircle,
  History,
  Info,
  KeyRound,
  Layers,
  LayoutGrid,
  Library,
  List,
  Lock,
  Menu,
  Monitor,
  Moon,
  Package,
  Pause,
  Play,
  RefreshCw,
  Search,
  Settings,
  ShieldCheck,
  SlidersHorizontal,
  Sun,
  Tag,
  Trash2,
  X,
  XCircle,
} from 'lucide-react';

export type IconName =
  | 'overview'
  | 'discover'
  | 'freeToKeep'
  | 'dlcs'
  | 'freeToPlay'
  | 'queue'
  | 'library'
  | 'history'
  | 'statistics'
  | 'providers'
  | 'settings'
  | 'scan'
  | 'search'
  | 'filter'
  | 'grid'
  | 'table'
  | 'external'
  | 'lock'
  | 'shieldCheck'
  | 'key'
  | 'clock'
  | 'warning'
  | 'error'
  | 'pause'
  | 'play'
  | 'checkSquare'
  | 'chevronLeft'
  | 'chevronRight'
  | 'chevronDown'
  | 'menu'
  | 'close'
  | 'sun'
  | 'moon'
  | 'system'
  | 'globe'
  | 'bell'
  | 'database'
  | 'backup'
  | 'download'
  | 'json'
  | 'csv'
  | 'trash'
  | 'info'
  | 'help'
  | 'package'
  | 'tag'
  | 'hardDrive';

const ICON_MAP: Record<IconName, LucideIcon> = {
  overview: Layers,
  discover: Compass,
  freeToKeep: Gift,
  dlcs: Package,
  freeToPlay: Archive,
  queue: CheckSquare,
  library: Library,
  history: History,
  statistics: Activity,
  providers: HardDrive,
  settings: Settings,
  scan: RefreshCw,
  search: Search,
  filter: SlidersHorizontal,
  grid: LayoutGrid,
  table: List,
  external: ExternalLink,
  lock: Lock,
  shieldCheck: ShieldCheck,
  key: KeyRound,
  clock: Clock,
  warning: AlertTriangle,
  error: XCircle,
  pause: Pause,
  play: Play,
  checkSquare: CheckSquare,
  chevronLeft: ChevronLeft,
  chevronRight: ChevronRight,
  chevronDown: ChevronDown,
  menu: Menu,
  close: X,
  sun: Sun,
  moon: Moon,
  system: Monitor,
  globe: Globe,
  bell: Bell,
  database: Database,
  backup: FolderArchive,
  download: Download,
  json: FileJson,
  csv: FileSpreadsheet,
  trash: Trash2,
  info: Info,
  help: HelpCircle,
  package: Package,
  tag: Tag,
  hardDrive: HardDrive,
};

interface IconProps {
  name: IconName;
  size?: number;
  className?: string;
}

export function Icon({ name, size = 16, className }: IconProps) {
  const Component = ICON_MAP[name];
  return <Component size={size} strokeWidth={1.5} aria-hidden="true" className={className} />;
}
