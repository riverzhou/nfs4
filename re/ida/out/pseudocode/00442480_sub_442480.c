int sub_442480()
{
  int v0; // eax
  int v1; // eax
  int v2; // esi
  int v4; // [esp+4h] [ebp-8h]
  int v5; // [esp+4h] [ebp-8h]
  int v6; // [esp+4h] [ebp-8h]
  int v7; // [esp+4h] [ebp-8h]
  int v8; // [esp+4h] [ebp-8h]
  int v9; // [esp+4h] [ebp-8h]

  sub_441D20();
  dword_72B830 = dword_7C4B40;
  sub_4734F0();
  v4 = sub_47EE80();
  *(_BYTE *)(v4 + 8) &= 0x7Eu;
  if ( sub_472EA0() != 0 || sub_473090() == 1 || sub_472E50() != 0 )
    *(_BYTE *)(v4 + 8) |= 0x81u;
  v5 = sub_47EE80();
  *(_BYTE *)(v5 + 8) &= ~1u;
  if ( sub_472EA0() != 0 || sub_473090() == 1 || sub_472E50() != 0 )
    *(_BYTE *)(v5 + 8) |= 1u;
  if ( sub_472BE0() == 0 || sub_472C30() != 0 )
  {
    v1 = sub_47EE80();
    *(_BYTE *)(v1 + 8) |= 1u;
    v7 = sub_47EE80();
    *(_BYTE *)(v7 + 8) |= 1u;
    dword_7C4B4C = 0;
  }
  else
  {
    v0 = sub_47EE80();
    *(_BYTE *)(v0 + 8) &= ~1u;
    v6 = sub_47EE80();
    *(_BYTE *)(v6 + 8) &= 0x7Eu;
  }
  if ( sub_472C30() != 0 )
    dword_7C4B4C = 1;
  v8 = sub_47EE80();
  *(_BYTE *)(v8 + 8) &= ~1u;
  if ( sub_472EA0() != 0 || dword_7C4BEC > 1 )
    *(_BYTE *)(v8 + 8) |= 1u;
  v9 = sub_47EE80();
  v2 = dword_7C4BEC;
  *(_BYTE *)(v9 + 8) |= 1u;
  if ( v2 <= 1 && sub_472A50() != 0 )
    *(_BYTE *)(v9 + 8) &= ~1u;
  return 0;
}
