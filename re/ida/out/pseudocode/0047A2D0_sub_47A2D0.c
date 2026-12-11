int __usercall sub_47A2D0@<eax>(int a1@<eax>)
{
  int v2; // ecx
  int v3; // [esp+8h] [ebp-14h]

  if ( (*(_BYTE *)(a1 + 8) & 0x20) == 0 )
    return 1;
  if ( *(char *)(a1 + 8) < 0 )
    return 1;
  if ( (*(_BYTE *)(a1 + 8) & 1) != 0 )
    return 1;
  sub_492430(a1);
  strcmp_();
  if ( sub_472EA0() != 0 || sub_473090() == 0 || (v3 = sub_4730C0()) < 0 )
  {
    *(_BYTE *)(a1 + 8) |= 0x80u;
    *(_BYTE *)(a1 + 8) &= ~0x20u;
    return 0;
  }
  else
  {
    if ( sub_473180(v2, *(_DWORD *)(a1 + 128)) != v3 )
    {
      sub_4731F0();
      sub_44F0F0(aPlayerChanging);
    }
    return 1;
  }
}
