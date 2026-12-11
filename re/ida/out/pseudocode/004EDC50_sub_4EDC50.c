int __usercall sub_4EDC50@<eax>(int a1@<eax>, __int16 *a2@<edx>, int a3@<ecx>, int a4@<ebx>)
{
  int v8; // [esp+10h] [ebp-24h]
  int i; // [esp+14h] [ebp-20h]
  int v10; // [esp+1Ch] [ebp-18h]
  __int16 *v11; // [esp+20h] [ebp-14h]
  _WORD *v12; // [esp+24h] [ebp-10h]

  v8 = sub_4EDBA0();
  if ( v8 == 3 )
    return dword_9E8004(a1, a2, 0);
  if ( v8 != 7 )
    return sub_4010E0(aInvalidCarText);
  v10 = sub_545990();
  v12 = (_WORD *)v10;
  v11 = a2;
  for ( i = 0; i < a3 * a4; ++i )
  {
    if ( *v11 >> 15 != 0 )
      *v12 = (*v11 >> 2) & 0xF0F0 | (*v11 >> 3) & 0xFF00 | (*v11 >> 1) & 0xF00F;
    else
      *v12 = 0;
    ++v11;
    ++v12;
  }
  dword_9E8004(a1, v10, 0);
  return sub_545B30();
}
