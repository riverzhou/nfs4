int __usercall sub_44E150@<eax>(int a1@<eax>, int a2@<ecx>)
{
  double v2; // st7
  int v5; // [esp+18h] [ebp-10h]
  int i; // [esp+1Ch] [ebp-Ch]
  int v7; // [esp+20h] [ebp-8h]

  for ( i = 0; i < dword_661A60; ++i )
  {
    v5 = dword_661A88[i];
    if ( *(_BYTE *)(v5 + 4) != 0 )
    {
      *(float *)(v5 + 532) = sub_44DFD0((float *)v5, a2);
      v2 = sub_4F67D0();
      *(float *)(v5 + 2072) = v2;
      *(_DWORD *)(v5 + 1476) = sub_41CCE0(*(_DWORD *)(v5 + 248), *(float *)(v5 + 2072));
      sub_547250(*(float *)(v5 + 352), *(float *)(v5 + 360));
      *(_DWORD *)(v5 + 520) = (int)(v2 * dbl_5933AD);
      *(float *)(v5 + 2080) = sub_44E070((float *)v5);
      *(float *)(v5 + 2084) = fabs(*(float *)(v5 + 2080));
      *(_DWORD *)(v5 + 1364) = (sub_5470C0(
                                  *(_DWORD *)(dword_64F1A4 + 84 * *(_DWORD *)(v5 + 248) + 24),
                                  *(_DWORD *)(dword_64F1A4 + 84 * *(_DWORD *)(v5 + 248) + 28),
                                  *(_DWORD *)(dword_64F1A4 + 84 * *(_DWORD *)(v5 + 248) + 32)) <= 0.0)
                             ^ dword_7C4CF0;
      if ( *(_WORD *)(v5 + 320) != 0 )
      {
        v7 = *(_DWORD *)(v5 + 508);
        sub_44DEF0((_DWORD *)v5);
        if ( v7 != *(_DWORD *)(v5 + 508) && dword_7C4D24 == *(_DWORD *)(v5 + 488) )
          dword_8290A8 = *(_DWORD *)(v5 + 508);
        sub_44E0D0((_DWORD *)v5);
      }
    }
  }
  sub_44EE00();
  return a1;
}
