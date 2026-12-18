import type { LucideIcon } from 'lucide-react';
import {
  Activity,
  AlertTriangle,
  Archive,
  Bell,
  BookOpen,
  Boxes,
  CheckSquare,
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  Clock,
  Compass,
  Copy,
  Cpu,
  Database,
  Download,
  ExternalLink,
  FileJson,
  FileSpreadsheet,
  Film,
  FolderArchive,
  FolderKanban,
  Gift,
  Globe,
  HardDrive,
  Heart,
  HelpCircle,
  History,
  Info,
  KeyRound,
  Layers,
  LayoutGrid,
  Library,
  List,
  ListTodo,
  Lock,
  Maximize2,
  Menu,
  Monitor,
  Moon,
  Network,
  Package,
  Pause,
  Pin,
  Play,
  Radar,
  RefreshCw,
  Search,
  Server,
  Settings,
  ShieldAlert,
  ShieldCheck,
  Shuffle,
  SlidersHorizontal,
  Star,
  Stethoscope,
  Subtitles,
  Sun,
  Tag,
  Trash2,
  Undo2,
  Users,
  Volume2,
  VolumeX,
  WifiOff,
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
  | 'shieldAlert'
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
  | 'hardDrive'
  | 'radar'
  | 'film'
  | 'bundles'
  | 'heart'
  | 'copy'
  | 'cpu'
  | 'shuffle'
  | 'network'
  | 'stethoscope'
  | 'listTodo'
  | 'bookOpen'
  | 'folders'
  | 'users'
  | 'server'
  | 'star'
  | 'pin'
  | 'undo'
  | 'volumeOn'
  | 'volumeOff'
  | 'maximize'
  | 'captions'
  | 'wifiOff';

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
  shieldAlert: ShieldAlert,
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
  radar: Radar,
  film: Film,
  bundles: Boxes,
  heart: Heart,
  copy: Copy,
  cpu: Cpu,
  shuffle: Shuffle,
  network: Network,
  stethoscope: Stethoscope,
  listTodo: ListTodo,
  bookOpen: BookOpen,
  folders: FolderKanban,
  users: Users,
  server: Server,
  star: Star,
  pin: Pin,
  undo: Undo2,
  volumeOn: Volume2,
  volumeOff: VolumeX,
  maximize: Maximize2,
  captions: Subtitles,
  wifiOff: WifiOff,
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
