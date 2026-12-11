int sub_442780()
{
  int v0; // eax
  int v1; // eax
  char v2; // bh
  int v4; // [esp+4h] [ebp-4h]
  int v5; // [esp+4h] [ebp-4h]
  int v6; // [esp+4h] [ebp-4h]
  int v7; // [esp+4h] [ebp-4h]
  int v8; // [esp+4h] [ebp-4h]
  int v9; // [esp+4h] [ebp-4h]

  sub_441D20();
  dword_72B830 = dword_7C4B94;
  v4 = sub_47EE80();
  *(_BYTE *)(v4 + 8) |= 1u;
  if ( sub_472A50() != 0 )
    *(_BYTE *)(v4 + 8) &= ~1u;
  v5 = sub_47EE80();
  if ( sub_472EA0() != 0 || sub_473090() == 1 )
    *(_BYTE *)(v5 + 8) |= 0x81u;
  else
    *(_BYTE *)(v5 + 8) &= 0x7Eu;
  v6 = sub_47EE80();
  if ( sub_472EA0() != 0 || sub_473090() == 1 )
    *(_BYTE *)(v6 + 8) |= 1u;
  else
    *(_BYTE *)(v6 + 8) &= ~1u;
  if ( sub_472BE0() == 0 || sub_472C30() != 0 )
  {
    v1 = sub_47EE80();
    *(_BYTE *)(v1 + 8) |= 1u;
    v8 = sub_47EE80();
    v2 = *(_BYTE *)(v8 + 8) | 1;
    dword_7C4BA0 = 0;
    *(_BYTE *)(v8 + 8) = v2;
  }
  else
  {
    v0 = sub_47EE80();
    *(_BYTE *)(v0 + 8) &= ~1u;
    v7 = sub_47EE80();
    *(_BYTE *)(v7 + 8) &= 0x7Eu;
  }
  if ( sub_472C30() != 0 )
    dword_7C4BA0 = 1;
  v9 = sub_47EE80();
  if ( sub_472EA0() != 0 )
    *(_BYTE *)(v9 + 8) |= 1u;
  else
    *(_BYTE *)(v9 + 8) &= ~1u;
  return 0;
}
